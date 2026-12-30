// Fault lines: two layers of soft ground on rock under a building, at Antakya. The waves are
// chapter 2's (crates/mech/src/waves.rs).
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".antakya-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const plot = root.querySelector("canvas");
const TOP = 12; // Hz
const N = 300;
const PEAKS = [2.4, 5.3]; // HVSR at station 3126, Hz
let spectrum, ringing, at, building;

function solve() {
  const depth = Number(knob.depth.value);
  const speed = Number(knob.speed.value);
  building = 10 / Number(knob.storeys.value);
  // One soft layer, given to the solver as two halves; 5% damping, on rock of 1000 m/s.
  const out = array(
    wasm.site(depth / 2, speed, depth / 2, speed, 1900, 0.05, 1000, 2400, Math.min(building, TOP), TOP),
    1 + N,
  );
  at = out[0];
  spectrum = out.slice(1);
  const first = spectrum.findIndex((v, i) => i > 0 && i < N - 1 && v > spectrum[i - 1] && v >= spectrum[i + 1]);
  ringing = first < 0 ? NaN : ((first + 1) / N) * TOP;
}

function draw() {
  const { g, width, height, ink } = context(plot);
  const top = Math.max(...spectrum, 1);
  const x = (f) => MARGIN + (f / TOP) * (width - 2 * MARGIN);
  const y = (v) => height - 20 - (v / top) * (height - 40);
  g.strokeStyle = "#257de0";
  g.lineWidth = 2;
  g.beginPath();
  spectrum.forEach((v, i) => g.lineTo(x(((i + 1) / N) * TOP), y(v)));
  g.stroke();
  g.setLineDash([4, 4]);
  g.strokeStyle = ink;
  g.lineWidth = 1;
  for (const f of PEAKS) {
    g.beginPath();
    g.moveTo(x(f), 18);
    g.lineTo(x(f), height - 20);
    g.stroke();
  }
  g.setLineDash([]);
  g.strokeStyle = "#f47230";
  g.lineWidth = 3;
  g.beginPath();
  g.moveTo(x(building), 18);
  g.lineTo(x(building), height - 20);
  g.stroke();
  g.fillStyle = ink;
  g.fillText(`Amplification, up to ${top.toFixed(1)} times. Orange: the building.`, MARGIN, 12);
  for (let f = 0; f <= TOP; f += 2) g.fillText(`${f} Hz`, x(f) - (f === TOP ? 28 : f ? 10 : 0), height - 5);
}

function update() {
  solve();
  readouts(root.querySelector(".numbers"), [
    ["The ground first rings at", Number.isFinite(ringing) ? `${ringing.toFixed(1)} Hz` : `over ${TOP} Hz`],
    ["The building, roughly", `${building.toFixed(1)} Hz`],
    ["Amplification there", `${at.toFixed(1)} times`],
  ]);
  knob.depth.nextElementSibling.value = `${knob.depth.value} m`;
  knob.speed.nextElementSibling.value = `${knob.speed.value} m/s`;
  knob.storeys.nextElementSibling.value = knob.storeys.value;
  root.dataset.ringing = ringing;
  root.dataset.at = at;
  draw();
}

for (const i of Object.values(knob)) i.oninput = update;
solve();
redraw(root, update);
