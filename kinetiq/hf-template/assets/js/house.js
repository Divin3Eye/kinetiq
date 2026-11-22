/* House motion library: After-Effects-style eases + reusable eased moves.
   Rule: every shape has an eased entrance (lands decelerating), a settle, and an exit (accelerates away). Never linear. */
(function () {
  gsap.registerPlugin(CustomEase);
  // AE "Easy Ease" 75% influence on both keys (the graph-editor S-curve)
  CustomEase.create("ae", "M0,0 C0.75,0 0.25,1 1,1");
  // AE ease-out only (easy ease in on the landing key, 85%)
  CustomEase.create("aeOut", "M0,0 C0.15,0.6 0.15,1 1,1");
  // AE ease-in only (for exits)
  CustomEase.create("aeIn", "M0,0 C0.85,0 0.85,0.4 1,1");
  const H = (window.HOUSE = {});
  H.EASE_IN = "power3.out";    // entrances: land decelerating
  H.EASE_OUT = "power2.in";    // exits: accelerate away
  H.SPRING = "back.out(1.7)";  // max ONE visible overshoot per beat
  /* pop(tl, sel, t, hold): scale/y entrance, tiny settle drift while held, accelerate-away exit.
     Use fromTo only (seek-safe). Times are composition seconds. */
  H.pop = function (tl, sel, t, hold, o) {
    o = o || {};
    const dy = o.dy == null ? 60 : o.dy, din = o.din || 0.42, dout = o.dout || 0.28;
    tl.fromTo(sel, { opacity: 0, y: dy, scale: o.s0 || 0.86, rotation: o.r0 || 0 },
      { opacity: 1, y: 0, scale: 1, rotation: 0, duration: din, ease: o.spring ? H.SPRING : H.EASE_IN }, t);
    tl.fromTo(sel, { y: 0 }, { y: o.drift == null ? -10 : o.drift, duration: Math.max(0.01, hold - din - dout), ease: "none" }, t + din); // living hold, sub-pixel drift
    tl.fromTo(sel, { opacity: 1 }, { opacity: 0, y: "-=" + (o.dyOut || 50), scale: o.s1 || 0.96, duration: dout, ease: H.EASE_OUT }, t + hold - dout);
  };
  /* slam(tl, sel, t, hold): big kinetic title, comes in from 1.4x with a quick settle */
  H.slam = function (tl, sel, t, hold) {
    tl.fromTo(sel, { opacity: 0, scale: 1.45, filter: "blur(6px)" }, { opacity: 1, scale: 1, filter: "blur(0px)", duration: 0.32, ease: "expo.out" }, t);
    tl.fromTo(sel, { scale: 1 }, { scale: 1.04, duration: Math.max(0.01, hold - 0.6), ease: "none" }, t + 0.32);
    tl.fromTo(sel, { opacity: 1 }, { opacity: 0, scale: 0.9, duration: 0.25, ease: H.EASE_OUT }, t + hold - 0.25);
  };
  /* countUp(tl, el, t, dur, from, to, fmt): number that counts with an AE ease (Indian grouping by default) */
  H.countUp = function (tl, el, t, dur, from, to, fmt) {
    const node = typeof el === "string" ? document.querySelector(el) : el;
    const f = fmt || ((v) => Math.round(v).toLocaleString("en-IN"));
    const o = { v: from };
    tl.fromTo(o, { v: from }, { v: to, duration: dur, ease: "ae", onUpdate: () => (node.textContent = f(o.v)) }, t);
  };
  /* draw(tl, path, t, dur): SVG line draw with AE ease (set stroke-dasharray on the path) */
  H.draw = function (tl, sel, t, dur) {
    document.querySelectorAll(sel).forEach((p) => { const L = p.getTotalLength(); p.style.strokeDasharray = L; p.style.strokeDashoffset = L; });
    tl.fromTo(sel, { strokeDashoffset: (i, el) => el.getTotalLength() }, { strokeDashoffset: 0, duration: dur, ease: "ae" }, t);
  };
  /* captions(tl): animates every .cap written by `facecut.py captions`.
     Entrance 0.8 -> 1.06 -> 1.0 + 4px lift (160 ms, back-out), karaoke colour on each word at its real aligned time. */
  H.captions = function (tl) {
    document.querySelectorAll(".cap").forEach((cap) => {
      const s = parseFloat(cap.dataset.start), d = parseFloat(cap.dataset.duration);
      const inner = cap.querySelector(".cap-in");
      tl.fromTo(inner, { scale: 0.8, y: 4, opacity: 0 }, { scale: 1, y: 0, opacity: 1, duration: 0.16, ease: "back.out(2.2)" }, s);
      tl.fromTo(inner, { opacity: 1 }, { opacity: 0, duration: 0.08, ease: H.EASE_OUT }, s + d - 0.08);
      const ws = [...cap.querySelectorAll(".w")];
      ws.forEach((w, i) => {
        const t = parseFloat(w.dataset.t), tn = i + 1 < ws.length ? parseFloat(ws[i + 1].dataset.t) : s + d;
        if (w.classList.contains("em")) return; // key word keeps the accent colour
        tl.fromTo(w, { color: "#FFFFFF" }, { color: "#F6E7A1", duration: 0.06, ease: "power1.out" }, Math.max(s, t));
        tl.fromTo(w, { color: "#F6E7A1" }, { color: "#FFFFFF", duration: 0.06, ease: "power1.in" }, Math.max(s, tn - 0.02));
      });
    });
  };
})();
