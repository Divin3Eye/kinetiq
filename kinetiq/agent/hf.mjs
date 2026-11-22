// Kinetiq <-> HyperFrames tools for the assistant (in-process MCP server "kinetiq_hf").
// The AI authors motion graphics as HyperFrames compositions (HTML/CSS/GSAP, its strongest medium),
// renders them to transparent PNG sequences and places them on Kinetiq's timeline.
import { tool, createSdkMcpServer } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";
import { spawn } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const TEMPLATE = path.join(HERE, "..", "hf-template");
const HF_BIN = path.join(HERE, "node_modules", "hyperframes", "bin", "hyperframes.mjs");

const ok = (obj, extra = []) => ({ content: [{ type: "text", text: typeof obj === "string" ? obj : JSON.stringify(obj, null, 1) }, ...extra] });
const fail = (msg) => ({ content: [{ type: "text", text: msg }], isError: true });
const safeName = (n) => String(n || "").toLowerCase().replace(/[^a-z0-9-_]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 48);

function run(cmd, args, cwd, timeoutMs = 20 * 60 * 1000) {
  return new Promise((resolve) => {
    const env = { ...process.env, HYPERFRAMES_NO_TELEMETRY: "1", HYPERFRAMES_SKIP_SKILLS: "1" };
    const p = spawn(cmd, args, { cwd, env, windowsHide: true });
    let out = "", err = "";
    p.stdout.on("data", (d) => (out += d));
    p.stderr.on("data", (d) => (err += d));
    const t = setTimeout(() => p.kill(), timeoutMs);
    p.on("close", (code) => { clearTimeout(t); resolve({ code, out, err }); });
    p.on("error", (e) => { clearTimeout(t); resolve({ code: -1, out, err: String(e) }); });
  });
}
const hf = (args, cwd, timeoutMs) => run(process.execPath, [hfBin(), ...args], cwd, timeoutMs);
function hfBin() {
  if (fs.existsSync(HF_BIN)) return HF_BIN;
  const pkg = JSON.parse(fs.readFileSync(path.join(HERE, "node_modules", "hyperframes", "package.json"), "utf8"));
  const b = typeof pkg.bin === "string" ? pkg.bin : pkg.bin?.hyperframes;
  return path.join(HERE, "node_modules", "hyperframes", b);
}

// ---- Kinetiq control channel (JSON lines over loopback TCP) ----
function control(port, method, params) {
  return new Promise((resolve, reject) => {
    const s = net.createConnection({ host: "127.0.0.1", port }, () => s.write(JSON.stringify({ id: 1, method, params }) + "\n"));
    let buf = "";
    s.setTimeout(60000, () => { s.destroy(); reject(new Error("control channel timeout")); });
    s.on("data", (d) => {
      buf += d;
      const i = buf.indexOf("\n");
      if (i >= 0) { s.end(); try { const m = JSON.parse(buf.slice(0, i)); m.error ? reject(new Error(JSON.stringify(m.error))) : resolve(m.result); } catch (e) { reject(e); } }
    });
    s.on("error", reject);
  });
}
const exec = (port, command, params = {}) => control(port, "engine.execute", { command, params });

function skeleton({ width, height, fps, duration, transparent }) {
  const bg = transparent ? "transparent" : "#F3EEE4";
  return `<!doctype html>
<!-- Kinetiq HyperFrames composition. Each graphic: class="clip gfx", stable id, data-start, data-duration, data-track-index.
     Animate ONLY inside the paused GSAP timeline below (fromTo, seek-safe). House moves: HOUSE.pop / slam / countUp / draw. -->
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=${width}, height=${height}" />
<script src="assets/js/gsap.min.js"></script>
<script src="assets/js/CustomEase.min.js"></script>
<script src="assets/js/house.js"></script>
<style>
@font-face { font-family: "Jakarta"; src: url("assets/fonts/PlusJakartaSans.ttf"); font-weight: 200 800; }
@font-face { font-family: "Anton"; src: url("assets/fonts/Anton-Regular.ttf"); }
@font-face { font-family: "BarlowC"; src: url("assets/fonts/BarlowCondensed-Black.ttf"); font-weight: 900; }
@font-face { font-family: "Kalam"; src: url("assets/fonts/Kalam-Bold.ttf"); font-weight: 700; }
:root { --accent: #E8743B; --accent2: #F6E7A1; --paper: #F3EEE4; --ink: #1B1B1D; --grey: #8A857C; }
* { margin: 0; padding: 0; box-sizing: border-box; }
html, body { width: ${width}px; height: ${height}px; overflow: hidden; background: ${bg}; }
#root { position: relative; width: ${width}px; height: ${height}px; overflow: hidden; }
.gfx { position: absolute; z-index: 10; }
</style>
</head>
<body>
<div id="root" data-composition-id="main" data-start="0" data-duration="${duration}" data-width="${width}" data-height="${height}" data-fps="${fps}">
  <!-- GRAPHICS GO HERE -->
</div>
<script>
  const tl = gsap.timeline({ paused: true });
  // timeline (seconds)
  window.__timelines["main"] = tl;
</script>
</body>
</html>
`;
}

export function hfServer(cfg) {
  const ws = cfg.cwd;
  const root = path.join(ws, "hf");
  const art = cfg.artifactsDir || path.join(ws, "Artifacts");
  const port = Number(cfg.agentPort || (cfg.mcp?.args || [])[(cfg.mcp?.args || []).indexOf("--bridge") + 1] || 9888);
  const dir = (name) => path.join(root, safeName(name));

  const hfNew = tool("hf_new",
    "Create a new HyperFrames composition folder (house fonts, GSAP, CustomEase, house.js) for one motion-graphics piece. " +
    "Then write its index.html (HTML/CSS + one paused GSAP timeline). Use transparent:true for overlays placed over other layers.",
    { name: z.string(), width: z.number().int().default(1920), height: z.number().int().default(1080), fps: z.number().int().default(30),
      duration: z.number().default(6), transparent: z.boolean().default(true) },
    async (a) => {
      const d = dir(a.name);
      if (!safeName(a.name)) return fail("give a name");
      fs.mkdirSync(d, { recursive: true });
      fs.cpSync(path.join(TEMPLATE, "assets"), path.join(d, "assets"), { recursive: true });
      const index = path.join(d, "index.html");
      if (!fs.existsSync(index)) fs.writeFileSync(index, skeleton(a));
      return ok({ folder: d.replace(/\\/g, "/"), index: index.replace(/\\/g, "/"),
        next: "Write the graphics into index.html (Write/Edit tool), then hf_check, then hf_look, then hf_render." });
    });

  const hfCheck = tool("hf_check", "Lint a composition (structure, timing, seek-safety). Fix every error before rendering.",
    { name: z.string() },
    async (a) => {
      const r = await hf(["check", "--json", dir(a.name)], ws, 5 * 60 * 1000);
      const txt = (r.out || r.err).slice(0, 6000);
      return r.code === 0 ? ok(txt) : fail(txt || `check failed (exit ${r.code})`);
    });

  const hfLook = tool("hf_look",
    "Render stills of a composition at given times and return ONE contact sheet image to look at (the LOOK step). " +
    "Use it after building each beat; score against the QA checklist and fix before moving on.",
    { name: z.string(), times: z.array(z.number()).min(1).max(12) },
    async (a) => {
      const d = dir(a.name), out = path.join(d, ".look");
      fs.rmSync(out, { recursive: true, force: true });
      const r = await hf(["snapshot", d, "--at", a.times.join(","), "--no-end", "-o", out], ws, 5 * 60 * 1000);
      const shots = fs.existsSync(out) ? fs.readdirSync(out).filter((f) => f.endsWith(".png")).sort((x, y) => parseFloat(x.slice(3)) - parseFloat(y.slice(3))) : [];
      if (!shots.length) return fail((r.err || r.out || "snapshot produced no images").slice(0, 3000));
      const sheet = path.join(art, `${safeName(a.name)}_look.jpg`);
      fs.mkdirSync(art, { recursive: true });
      const cols = Math.min(4, shots.length), rows = Math.ceil(shots.length / cols);
      const ins = shots.flatMap((f) => ["-i", path.join(out, f)]);
      const scaled = shots.map((_, i) => `[${i}:v]scale=480:-2,drawtext=text='${a.times[i] ?? ""}s':x=8:y=8:fontsize=22:fontcolor=white:box=1:boxcolor=black@0.5[v${i}]`).join(";");
      let filter;
      if (shots.length === 1) filter = `${scaled};[v0]copy[o]`;
      else {
        // xstack layout with uniform cells: x = col*w0, y = row*h0
        const lay = shots.map((_, i) => `${(i % cols) ? Array.from({ length: i % cols }, () => "w0").join("+") : "0"}_${Math.floor(i / cols) ? Array.from({ length: Math.floor(i / cols) }, () => "h0").join("+") : "0"}`).join("|");
        filter = `${scaled};${shots.map((_, i) => `[v${i}]`).join("")}xstack=inputs=${shots.length}:layout=${lay}:fill=black[o]`;
      }
      const fr = await run("ffmpeg", ["-v", "error", "-y", ...ins, "-filter_complex", filter, "-map", "[o]", "-frames:v", "1", "-q:v", "4", sheet], ws, 120000);
      if (fr.code !== 0) return fail("contact sheet failed: " + fr.err.slice(0, 2000));
      const b64 = fs.readFileSync(sheet).toString("base64");
      return ok({ sheet: sheet.replace(/\\/g, "/"), times: a.times }, [{ type: "image", data: b64, mimeType: "image/jpeg" }]);
    });

  const hfRender = tool("hf_render",
    "Render a composition to a transparent PNG sequence and (by default) import it into the open Kinetiq project and add it to the " +
    "active comp at `at` seconds. Re-rendering an already imported piece refreshes it in place (no new layer).",
    { name: z.string(), at: z.number().default(0), addToComp: z.boolean().default(true), fps: z.number().int().optional() },
    async (a) => {
      const d = dir(a.name), frames = path.join(d, "frames");
      const already = fs.existsSync(path.join(d, ".imported"));
      fs.rmSync(frames, { recursive: true, force: true });
      const args = ["render", d, "--format", "png-sequence", "-o", frames, "--quiet"];
      if (a.fps) args.push("--fps", String(a.fps));
      const t0 = Date.now();
      const r = await hf(args, ws);
      const files = fs.existsSync(frames) ? fs.readdirSync(frames).filter((f) => f.endsWith(".png")).sort() : [];
      if (r.code !== 0 || !files.length) return fail(("render failed: " + (r.err || r.out)).slice(0, 4000));
      const res = { frames: files.length, folder: frames.replace(/\\/g, "/"), seconds: Math.round((Date.now() - t0) / 1000) };
      try {
        if (already) {
          const prev = JSON.parse(fs.readFileSync(path.join(d, ".imported"), "utf8"));
          res.kinetiq = prev.item != null ? await exec(port, "file.reloadFootage", { item: prev.item }) : await exec(port, "footage.reloadChanged", {});
          res.note = "refreshed the existing layer in place";
        } else if (a.addToComp) {
          const first = path.join(frames, files[0]).replace(/\\/g, "/");
          const imp = await exec(port, "file.import", { paths: [first], sequence: true });
          res.imported = imp;
          const first0 = imp?.items?.[0]; const item = (first0 && typeof first0 === "object" ? first0.id : first0) ?? imp?.item ?? imp?.id ?? null;
          if (item != null) {
            res.layer = await exec(port, "layer.addItem", { item, time: a.at });
          } else res.note = "imported; add it with layer.addItem (item id not found in reply)";
          fs.writeFileSync(path.join(d, ".imported"), JSON.stringify({ at: a.at, item }));
        }
      } catch (e) { res.kinetiq_error = String(e.message || e); }
      return ok(res);
    });

  return createSdkMcpServer({ name: "kinetiq_hf", version: "0.1.0", tools: [hfNew, hfCheck, hfLook, hfRender] });
}
