# Kinetiq motion plan: HyperFrames inside Kinetiq (approach A)

**Problem** (the "Hire me as an editor" test, 2026-11-22): the result was clean but generic and thin. It was one word per screen,
the same bar motif every time, about 4 s long, with no story arc, layout variety or density. HyperFrames (the kit) gave the best
result because Claude is fluent in HTML/CSS/GSAP and the kit supplies a design system plus a registry of about 450 blocks plus a
plan → build → LOOK loop.

**Decision:** keep EffectCraft as the compositor and editor. Add HyperFrames as the AI's motion-graphics engine, hosted in Kinetiq as layers.
Both engines share one design system. Licence: HyperFrames is Apache-2.0 (keep its NOTICE).

## Phase 1: works without touching Rust (fastest path to good results)
1. **Kinetiq motion skill** (`kinetiq/skills/kinetiq-motion/SKILL.md`, loaded by the assistant):
   - Story first: brief → script/beat sheet (hook in 1–2 s, then proof, payoff, CTA) → user approves → build beat by beat.
   - Density rules: a new visual idea every 1–2 s, varied layouts per beat (full-screen type, split, card stack, UI mock,
     counter, montage), every element animates in, holds alive, and animates out. Background texture plus a camera drift.
   - House design tokens (fonts, palette, eases, spacing, safe zones) taken from the kit (`house.js`, `theme.css`, `TASTE.md`).
2. **`hyperframes_build` tool** in the sidecar (an in-process MCP tool):
   - The AI writes or edits a HyperFrames composition in `~/Documents/Kinetiq/hf/<name>/`, from registry blocks first.
   - The tool runs `hyperframes check`, renders a **transparent PNG sequence** (draft or final), and returns the frame folder plus a contact sheet.
   - The AI then imports the sequence into Kinetiq through the existing import/footage commands and places it on the timeline.
3. **LOOK loop:** after each beat, a contact sheet scored against `QA_CHECKLIST.md`; fix before moving on (at least 2 rounds).

## Phase 2: a native HyperFrames layer (Rust)
- A layer type "HyperFrames" that points at a composition folder and is cached per frame. It re-renders only changed frames
  when the HTML changes (file watcher) and uses low-resolution draft previews while scrubbing.
- **Exposed settings:** `data-k-*` attributes in the HTML (text, colours, timing, sizes) appear as normal properties in
  Kinetiq's Properties panel; editing one re-renders the layer. Smith tweaks without code.

## Phase 3: recipe library + assets
- House recipes (title slam, kinetic line, card slide, counter, lower third, transitions, camera push) as tested HF blocks.
- An Assets panel: the user's clips, logos and fonts, plus the kit's licensed SFX library; the AI places SFX on every hit.

## Risks
- Render speed on 8 GB RAM (a 10 s HF draft took 348 s in the smoke test): cache, drafts while iterating, final render once.
- Two renderers: keep fps, colour (sRGB/BT.709) and timing aligned.
