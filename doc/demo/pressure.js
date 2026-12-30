// Fault lines: water pressure spreading to faults (crates/mech/src/trigger.rs).
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".pressure-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [ground, curve] = ["ground", "curve"].map((c) => root.querySelector(`canvas.${c}`));
const YEAR = 3.156e7;
const REACH = 20e3; // m
let all, value;

function plot(canvas, data, most, along, title, needed) {
  const { g, width, height, ink } = context(canvas);
  const x = (i) => MARGIN + (i / 200) * (width - 2 * MARGIN);
  const y = (v) => height - 18 - (v / most) * (height - 36);
  g.strokeStyle = ink;
  g.globalAlpha = 0.4;
  g.beginPath();
  g.moveTo(MARGIN, y(most));
  g.lineTo(MARGIN, y(0));
  g.lineTo(width - MARGIN, y(0));
  g.stroke();
  g.globalAlpha = 1;
  if (needed !== undefined) {
    g.strokeStyle = "#f47230";
    g.setLineDash([5, 4]);
    g.beginPath();
    g.moveTo(MARGIN, y(needed));
    g.lineTo(width - MARGIN, y(needed));
    g.stroke();
    g.setLineDash([]);
  }
  g.strokeStyle = "#257de0";
  g.lineWidth = 2;
  g.beginPath();
  data.forEach((v, i) => g.lineTo(x(i), y(Math.min(v, most))));
  g.stroke();
  g.fillStyle = ink;
  g.fillText(title, MARGIN, 12);
  g.textAlign = "right";
  g.fillText(along, width - MARGIN, height - 4);
}

function draw() {
  plot(curve, all.slice(1, 202), value.source, `${REACH / 1000} km from the source`, `Pressure rise, up to ${value.source} MPa. Orange: what the fault lacks.`, value.needed);
  const front = Array.from(all.slice(202), (m) => m / 1000);
  plot(ground, front, Math.max(1, front.at(-1) * 1.1), `${value.years} years`, `How far faults can slip, km: now ${front.at(-1).toFixed(1)}`);
}

function update() {
  value = {
    source: Number(knob.source.value),
    needed: Number(knob.needed.value),
    years: Number(knob.years.value),
    d: 10 ** Number(knob.d.value),
  };
  all = array(wasm.pressure_front(value.source, value.needed, value.years * YEAR, value.d, REACH), 403);
  const front = all[0] / 1000;
  readouts(root.querySelector(".numbers"), [
    ["Faults within", `${front.toFixed(1)} km can slip`],
    ["Diffusivity", `${value.d.toPrecision(2)} m²/s`],
  ]);
  knob.source.nextElementSibling.value = `${value.source} MPa`;
  knob.needed.nextElementSibling.value = `${value.needed} MPa`;
  knob.years.nextElementSibling.value = `${value.years} years`;
  knob.d.nextElementSibling.value = `${value.d.toPrecision(2)} m²/s`;
  root.dataset.front = front;
  draw();
}

for (const i of Object.values(knob)) i.oninput = update;
redraw(root, update);
