// Fault lines: what the surface does above a dipping fault or a dike (crates/mech/src/dip.rs).
// Each `.dip-demo` offers cases:
//   data-cases='[["name", top km, width km, dip°, slip m, opening m, gap km, half-width km], …]'
// Positive slip is a thrust, negative a normal fault. A gap over zero adds a second fault that
// far along, dipping the other way.
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

const NAMES = ["top", "width", "dip", "slip", "open", "gap"];
const UNITS = { top: " km", width: " km", dip: "°", slip: " m", open: " m", gap: " km" };
const PLACES = 241;

for (const root of document.querySelectorAll(".dip-demo")) {
  const cases = JSON.parse(root.dataset.cases);
  const knob = Object.fromEntries([...root.querySelectorAll("[data-name]")].map((i) => [i.dataset.name, i]));
  const [ground, curve] = ["ground", "curve"].map((c) => root.querySelector(`canvas.${c}`));
  for (const [name] of cases) knob.case.add(new Option(name));
  let half, value, moved;

  const load = () => {
    const c = cases[knob.case.selectedIndex];
    NAMES.forEach((n, i) => (knob[n].value = c[i + 1]));
    half = c[7];
  };

  const one = (reach) => {
    const { top, width, dip, slip, open } = value;
    const flat = array(wasm.dip_surface(top, width, dip, slip, open, reach), 2 * PLACES);
    return (i) => [flat[2 * i], flat[2 * i + 1]];
  };

  function solve() {
    value = Object.fromEntries(NAMES.map((n) => [n, Number(knob[n].value)]));
    const first = one(half);
    moved = Array.from({ length: PLACES }, (_, i) => first(i));
    if (value.gap > 0) {
      // The second fault is the mirror image of the first, about the middle of the gap.
      const step = half / 120;
      const long = Math.ceil((half + value.gap) / step);
      const wide = one(long * step);
      const at = (x) => {
        const k = Math.max(0, Math.min(PLACES - 1.001, (x / (long * step) + 1) * 120));
        const i = Math.floor(k);
        const f = k - i;
        return [0, 1].map((j) => wide(i)[j] * (1 - f) + wide(i + 1)[j] * f);
      };
      moved = moved.map(([u, w], i) => {
        const [mu, mw] = at(value.gap - (i - 120) * step);
        return [u - mu, w + mw];
      });
    }
  }

  const x = (km, width) => MARGIN + ((km / half + 1) / 2) * (width - 2 * MARGIN);

  function drawCurve() {
    const { g, width, height, ink } = context(curve);
    const most = Math.max(0.05, ...moved.flat().map(Math.abs));
    const y = (m) => height / 2 + 6 - (m / most) * (height / 2 - 20);
    g.strokeStyle = ink;
    g.globalAlpha = 0.4;
    g.beginPath();
    g.moveTo(MARGIN, y(0));
    g.lineTo(width - MARGIN, y(0));
    g.stroke();
    g.globalAlpha = 1;
    for (const [j, colour, dash] of [[1, "#f47230", []], [0, "#257de0", [5, 4]]]) {
      g.strokeStyle = colour;
      g.lineWidth = 2;
      g.setLineDash(dash);
      g.beginPath();
      moved.forEach((m, i) => g.lineTo(x((i / 120 - 1) * half, width), y(m[j])));
      g.stroke();
    }
    g.setLineDash([]);
    g.fillStyle = ink;
    g.fillText(`Surface movement, ±${most.toFixed(2)} m. Orange: up. Blue dashes: sideways.`, MARGIN, 12);
  }

  function drawGround() {
    const { g, width, height, ink } = context(ground);
    const scale = (width - 2 * MARGIN) / (2 * half); // the same across and down
    const { top, width: down, dip, gap, open } = value;
    const rad = (dip * Math.PI) / 180;
    g.fillStyle = "rgba(128, 128, 128, 0.15)";
    g.fillRect(MARGIN, 16, width - 2 * MARGIN, height - 30);
    g.strokeStyle = open > 0 ? "#f47230" : ink;
    g.lineWidth = open > 0 ? 5 : 3;
    for (const [from, way] of gap > 0 ? [[0, 1], [gap, -1]] : [[0, 1]]) {
      g.beginPath();
      g.moveTo(x(from, width), 16 + top * scale);
      g.lineTo(x(from + way * down * Math.cos(rad), width), 16 + (top + down * Math.sin(rad)) * scale);
      g.stroke();
    }
    g.fillStyle = ink;
    g.fillText(`A cut through the ground, ${Math.round(2 * half)} km across, true to scale`, MARGIN, 12);
  }

  function draw() {
    drawCurve();
    drawGround();
  }

  function update() {
    solve();
    const up = moved.map((m) => m[1]);
    const [high, low] = [Math.max(...up), Math.min(...up)];
    readouts(root.querySelector(".numbers"), [
      ["Highest rise", `${high.toFixed(2)} m`],
      ["Deepest fall", `${(-low).toFixed(2)} m`],
    ]);
    for (const n of NAMES) knob[n].nextElementSibling.value = `${knob[n].value}${UNITS[n]}`;
    root.dataset.high = high;
    root.dataset.low = low;
    draw();
  }

  knob.case.onchange = () => {
    load();
    update();
  };
  for (const n of NAMES) knob[n].oninput = update;
  load();
  redraw(root, update);
}
