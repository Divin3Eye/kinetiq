# Kinetiq: what this fork adds on top of EffectCraft

Kinetiq is a rebranded fork of [EffectCraft](https://github.com/storytold/effectcraft) (MIT OR Apache-2.0).
The upstream `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` stay. The ArtCraft name and logos are removed (they are trademarks, and forks must drop them).
Branch `kinetiq` holds our changes. Remote `upstream` points at storytold/effectcraft, so we can merge their daily fixes.

## Principles
- **Keep internal crate and module names (`effectcraft-*`)** so upstream merges stay easy. Rebrand what the user sees: the window title, About screen, menus, icons, installer, MCP server name and docs.
- Panels change engine state only through registered commands (an upstream rule we keep), so everything the chat does is undoable and works headless.
- Our new code lives in `kinetiq/` (sidecar, skills, docs) and in new modules inside `crates/ui-egui` (panels), so upstream conflicts stay rare.

## 1. AI chat panel: Claude Agent SDK inside the app

```
 Kinetiq app (Rust, egui)                      sidecar (Node, kinetiq/agent)
 ┌───────────────────────────┐  stdin/stdout   ┌──────────────────────────────┐
 │ Chat panel                │ ── JSON lines ─▶│ @anthropic-ai/claude-agent-sdk│
 │  - messages, tool steps    │◀── events ──────│  query() streaming            │
 │  - Stop / New chat         │                 │  settingSources user+project  │
 │ starts app with --control │                 │  mcpServers.kinetiq =         │
 └────────────┬──────────────┘                 │   effectcraft-cli mcp --bridge│
              │ control channel (TCP 9877)     └───────────────┬──────────────┘
              └──────────────────────── live edits ◀───────────┘
```
- The app starts its own control channel, then spawns `node kinetiq/agent/sidecar.mjs`.
- The sidecar runs the Agent SDK with the app's MCP bridge as a tool server. The agent edits the live project, and the user watches every change happen.
- Protocol (one JSON object per line):
  - app→sidecar: `{type:"user", text}`, `{type:"interrupt"}`, `{type:"reset"}`
  - sidecar→app: `{type:"assistant_delta", text}`, `{type:"tool_use", name, input}`, `{type:"tool_result", ok, summary}`, `{type:"done", cost?}`, `{type:"error", message}`
- Auth: the Agent SDK uses the local Claude Code login (the user's own subscription) for personal use.
  For selling to customers, switch the provider to an API key: Anthropic's terms don't allow reselling claude.ai subscription login.
- Undo: each agent turn should land as one undo group (via `batch` or a history label), so "undo the AI's last change" is one step.

## 2. Skills panel
- Sources: `~/.claude/skills/*/SKILL.md` (user) and `<project>/.claude/skills` (project). Same Agent Skills format as Claude Code, so the Agent SDK loads them with `settingSources`.
- Panel: a list with name and description, enable/disable, a markdown editor, New (from template), Duplicate, Import (folder/zip), Reveal in Explorer.

## 3. Plugins panel
- Shows MCP servers and plugin bundles (skills + MCP + commands) the agent can use. Add/remove MCP servers (stdio command or HTTP URL), toggle, and show the tools each one adds.

## 4. Artifacts panel
- Everything the agent makes: renders, frame sheets, scripts, exported files, QA reports. Shows thumbnails, versions, open/reveal, compare, and approve.

## Build
`cargo build --release -p effectcraft -p effectcraft-cli` (binaries keep their upstream names for now; the installer and shortcuts will say Kinetiq).
