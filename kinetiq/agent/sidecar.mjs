// Kinetiq chat sidecar: runs the Claude Agent SDK and bridges it to the editor over MCP.
// Started by the Kinetiq app. Protocol: one JSON object per line.
//   app -> sidecar (stdin):  {type:"user", text} | {type:"interrupt"} | {type:"reset"} | {type:"quit"}
//   sidecar -> app (stdout): {type:"ready", session?} | {type:"assistant_delta", text} | {type:"assistant", text}
//                            {type:"tool_use", id, name, input} | {type:"tool_result", id, ok, summary}
//                            {type:"done", ok, cost_usd?, turns?} | {type:"error", message} | {type:"status", text}
// Config: argv[2] is a JSON object {mcp:{command,args}, cwd, model?, permissionMode?, systemPrompt?}
import { query } from "@anthropic-ai/claude-agent-sdk";
import readline from "node:readline";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { hfServer } from "./hf.mjs";

const cfg = JSON.parse(process.argv[2] || "{}");
const send = (o) => process.stdout.write(JSON.stringify(o) + "\n");
const log = (...a) => process.stderr.write("[sidecar] " + a.join(" ") + "\n");

const SYSTEM = `You are Kinetiq's built-in motion-design assistant, running inside the Kinetiq editor (a motion-graphics
and compositing app). You edit the user's OPEN project live through the "kinetiq" MCP tools: discover commands with
list_commands / describe_command, inspect with get_state / get_comp / get_layer, change things with execute_command,
set_property, add_keyframe, add_effect and batch (prefer batch so one request = one undo step), and look at the result
with render_frame or screenshot before saying you're done. Use eased, After-Effects-style motion (never linear unless asked).
Keep replies short: say what you changed and what to check. Never export, delete files or overwrite the project file unless
the user asked. Save every frame sheet, render or file you make for the user into the Artifacts folder: ${cfg.artifactsDir || "(workspace)/Artifacts"}
(e.g. render_frame with path=<Artifacts>/<name>.png) so it shows in Kinetiq's Artifacts panel.
Facts about this live (bridged) editor, so you don't waste turns:
- The Artifacts folder already exists; render_frame cannot create folders, so only write directly into it.
- render_frame with "times" (a contact sheet) returns the image inline only; it can't be saved to a path here. To save frames,
  call render_frame once per time with path=<Artifacts>/<name>_<t>s.png and "inline": false. Use an inline sheet just to look.
- Prefer the kinetiq tools over shell commands. Don't stitch images with ffmpeg or Python unless the user asks.
- Use batch for multi-step edits (one undo step), and add_keyframe with interpolation for eased motion.

MOTION GRAPHICS: build designed motion graphics (titles, kinetic type, cards, counters, UI mockups, lower thirds, transitions) as
HyperFrames compositions with the kinetiq_hf tools (hf_new -> write index.html -> hf_check -> hf_look -> hf_render), NOT by hand-keyframing
Kinetiq layers. ALWAYS follow the "kinetiq-motion" skill for any video/motion request: plan the beat sheet first and show it, then build
beat by beat with the LOOK loop. Use Kinetiq's own tools for compositing, footage, colour, timing tweaks and checking the final comp.`;

// ---- input queue -> AsyncIterable<SDKUserMessage> (one long-lived session, multi-turn) ----
let pending = [], wake = null, closed = false;
async function* userStream() {
  while (!closed) {
    if (!pending.length) await new Promise((r) => (wake = r));
    while (pending.length) yield pending.shift();
  }
}
const push = (text) => {
  pending.push({ type: "user", message: { role: "user", content: text }, parent_tool_use_id: null, origin: { kind: "human" } });
  if (wake) { const w = wake; wake = null; w(); }
};

// Bundled Kinetiq skills (kinetiq/skills) are copied into the workspace's .claude/skills on start, so the
// assistant always has the current version (project-level skills; the user's own ~/.claude/skills load too).
function syncSkills() {
  try {
    const src = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "skills");
    const dst = path.join(cfg.cwd || process.cwd(), ".claude", "skills");
    if (fs.existsSync(src)) fs.cpSync(src, dst, { recursive: true });
  } catch (e) { log("skill sync failed", String(e)); }
}

let q = null;
function start() {
  syncSkills();
  const options = {
    cwd: cfg.cwd || process.cwd(),
    settingSources: ["user", "project"],          // loads ~/.claude/skills, plugins, CLAUDE.md like Claude Code
    includePartialMessages: true,
    permissionMode: cfg.permissionMode || "acceptEdits",
    // The editor's own tools are pre-approved (everything they do is undoable in Kinetiq).
    // Other MCP servers / shell tools still go through the SDK's normal permission rules.
    allowedTools: ["mcp__kinetiq", "mcp__kinetiq_hf", "Skill", ...(cfg.allowedTools || [])],
    systemPrompt: { type: "preset", preset: "claude_code", append: cfg.systemPrompt || SYSTEM },
    mcpServers: {
      ...(cfg.extraMcp || {}),
      ...(cfg.mcp ? { kinetiq: { type: "stdio", command: cfg.mcp.command, args: cfg.mcp.args || [] } } : {}),
      kinetiq_hf: hfServer(cfg),
    },
    ...(cfg.model ? { model: cfg.model } : {}),
  };
  q = query({ prompt: userStream(), options });
  pump(q).catch((e) => send({ type: "error", message: String(e?.message || e) }));
}

async function pump(stream) {
  for await (const m of stream) {
    switch (m.type) {
      case "system":
        if (m.subtype === "init") send({ type: "ready", session: m.session_id, model: m.model, tools: (m.tools || []).length,
          mcp: (m.mcp_servers || []).map((s) => `${s.name}:${s.status}`) });
        break;
      case "stream_event": {
        const ev = m.event;
        if (ev?.type === "content_block_delta" && ev.delta?.type === "text_delta") send({ type: "assistant_delta", text: ev.delta.text });
        break;
      }
      case "assistant":
        for (const b of m.message?.content || []) {
          if (b.type === "text") send({ type: "assistant", text: b.text });
          else if (b.type === "tool_use") send({ type: "tool_use", id: b.id, name: b.name, input: b.input });
        }
        break;
      case "user":
        for (const b of (Array.isArray(m.message?.content) ? m.message.content : [])) {
          if (b.type === "tool_result") {
            const txt = typeof b.content === "string" ? b.content
              : (b.content || []).filter((c) => c.type === "text").map((c) => c.text).join(" ");
            send({ type: "tool_result", id: b.tool_use_id, ok: !b.is_error, summary: (txt || "").slice(0, 300) });
          }
        }
        break;
      case "result":
        send({ type: "done", ok: m.subtype === "success", cost_usd: m.total_cost_usd, turns: m.num_turns,
          error: m.subtype === "success" ? undefined : m.subtype });
        break;
      default:
        break;
    }
  }
}

const rl = readline.createInterface({ input: process.stdin });
rl.on("line", async (line) => {
  let msg; try { msg = JSON.parse(line); } catch { return send({ type: "error", message: "bad json from app" }); }
  if (msg.type === "user") { if (!q) start(); push(String(msg.text || "")); }
  else if (msg.type === "interrupt") { try { await q?.interrupt(); send({ type: "status", text: "stopped" }); } catch (e) { send({ type: "error", message: String(e) }); } }
  else if (msg.type === "reset") { closed = true; if (wake) wake(); q = null; pending = []; closed = false; send({ type: "status", text: "new chat" }); }
  else if (msg.type === "quit") process.exit(0);
});
rl.on("close", () => process.exit(0));
send({ type: "status", text: "sidecar up" });
