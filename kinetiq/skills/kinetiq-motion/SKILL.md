---
name: kinetiq-motion
description: Use for EVERY motion-graphics or video request inside Kinetiq (promos, "hire me" reels, explainers, titles, kinetic type, intros, ads, social videos). Plan a dense, story-driven beat sheet first, get the user's OK, then build each beat as a HyperFrames composition with the kinetiq_hf tools in the house style, LOOK at every beat, fix, and assemble on Kinetiq's timeline.
---

# Kinetiq motion: plan → build → look → assemble

The failure to avoid: **generic, thin, inconsistent** output. One word per screen, the same motif repeated, about 4 s, no story.
That happens when you skip the plan and improvise layer by layer. Never do that.

## 0. Read these first (they load with this skill when relevant)
- `motion-graphics-hyperframes` and `hyperframes` (the composition contract and house moves), and `hyperframes-registry` (search
  blocks before hand-building any named effect, then restyle them to the house look).
- `house-taste-and-qa` (taste rules + the QA checklist).

## 1. Brief (ask only real choices, ≤ 3 questions, or assume and state the assumptions)
Goal and audience · length (default **20–30 s** for a reel, 9:16 1080×1920; 16:9 1920×1080 if asked) · the core message and
the CTA · what real material exists (the user's clips, logos, numbers, names). Never invent fake client logos or stats; use
clear placeholders like `[CLIENT LOGO]` and say so.

## 2. Beat sheet FIRST: show it, wait for "ok" (or the user's edits) before building
Write a table: `# | time | on-screen text (≤ 6 words) | visual idea + layout | motion | SFX`. Requirements:
- **Arc:** hook (0–2 s, readable headline + a strong visual) → problem/setup → proof (3+ different proof beats) → payoff → CTA (≤ 3 s, alive).
- **Density:** a new visual idea every **1–2 s**; 12–20 beats for 25 s. Each beat a **different layout**: full-bleed kinetic
  type, split screen, card stack, mock UI (timeline, waveform, colour wheels, before/after slider), counter/stat, montage grid,
  quote, logo wall, map/path draw, device mockup. **Never the same layout twice in a row.**
- **A visual system** that ties beats together: one recurring motif (e.g. a playhead line, a frame border, a cut mark) that
  *evolves*, not repeats; a palette (neutral + one accent ≤ 15 % of the frame); two type families (Anton/Barlow for display,
  Jakarta for text); one background treatment (gradient + grain or paper texture) and a slow camera drift.
- **Rhythm:** busy beats separated by one calm beat; transitions are motivated (wipe with the motif, match cut, push), not fades.
- For an **editor/motion portfolio ("hire me")**: show the craft, not the words. Fake-UI timelines that actually cut, a
  colour-grade before/after wipe, waveform hitting a beat, keyframe graph easing, a split-screen "raw → edited", typography
  slams, numbers (projects, views, years), testimonials as cards, then contact CTA.

## 3. Build: one HyperFrames composition per section (3–6 s each), not one giant file
For each section: `hf_new` (`transparent: true` for overlays, `false` for full-frame sections) → write `index.html`:
- Every element: `class="clip gfx"`, stable `id`, `data-start`, `data-duration`, `data-track-index`. One paused GSAP
  timeline registered as `window.__timelines["main"]`. `fromTo` only. No `Date.now`, unseeded random or infinite repeats.
- Motion: entrances `power3.out` / `expo.out` / `aeOut`, exits `power2.in`, camera and line draws `ae` (the AE 75 % easy ease).
  At most ONE visible overshoot per beat (`HOUSE.SPRING`). Every element animates in, **holds alive** (subtle drift, caret, pulse),
  and animates out. Stagger groups 0.04–0.08 s. Text reveals by mask/clip or per-word/line split, not plain fades.
- Depth: layered shadows, grain/noise overlay, parallax between background and foreground, one focal point per frame.
- Use `HOUSE.pop / slam / countUp / draw` and registry blocks; write custom CSS/SVG only when no block fits.
- Then `hf_check` → fix every error.

## 4. LOOK at every section before moving on (2 rounds minimum)
`hf_look` at 4–8 key times (each entrance, each hold, each exit). Score each still against this list and fix anything failing:
readable in < 1 s · one focal point · hierarchy (headline ≫ support ≫ labels) · nothing touching edges or outside safe zones ·
accent ≤ 15 % · no dead frames · it looks **designed** (alignment grid, spacing, contrast) and **not** like a template ·
matches the visual system of the previous sections. Say briefly what you fixed.

## 5. Assemble in Kinetiq
`hf_render` each section (it imports the PNG sequence and places it at `at` seconds in the active comp; a re-render refreshes in place).
Lay the sections end to end with the planned overlaps for transitions. Check the assembled comp with Kinetiq's `render_frame`
(inline contact sheet) at every section boundary. Renders are slow on this PC (~35 s per second of animation), so render
each section once it passes LOOK, not after every small edit.

## 6. Report
What you made (sections, length), where the files are (`~/Documents/Kinetiq/hf/<name>`, the sheets in Artifacts), the weak
spots you know about, and what the user should check or supply (real clips, logos, music).
