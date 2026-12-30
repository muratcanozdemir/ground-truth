// Fault lines: the sea floor drops, and the wave crosses to the shore (crates/mech/src/tsunami.rs).
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".tsunami-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [sea, shore] = ["ground", "curve"].map((c) => root.querySelector(`canvas.${c}`));
const KM = 45; // as in mech::tsunami
const SECONDS = 1500;
let wave;
let at = 0; // the frame shown

function solve() {
  const address = wasm.tsunami(Number(knob.deep.value), 1000 * Number(knob.shelf.value), Number(knob.drop.value), 10e3, SECONDS);
  const [every, places, frames] = array(address, 3);
  const all = array(address, 3 + places + frames + places * frames).slice(3);
  wave = {
    every, places, frames,
    depth: all.slice(0, places),
    shore: all.slice(places, places + frames),
    surface: all.slice(places + frames),
  };
}

/** A cut through the sea: the surface, much exaggerated, over the floor. */
function drawSea() {
  const { g, width, height, ink } = context(sea);
  const x = (i) => MARGIN + (i / (wave.places - 1)) * (width - 2 * MARGIN);
  const still = height * 0.35;
  const deepest = Math.max(...wave.depth);
  const floor = (d) => still + 12 + (d / deepest) * (height - still - 34);
  const tall = (still - 22) / Number(knob.drop.value) / 1.2;
  const surface = wave.surface.slice(at * wave.places, (at + 1) * wave.places);
  g.fillStyle = "rgba(37, 125, 224, 0.3)";
  g.beginPath();
  surface.forEach((h, i) => g.lineTo(x(i), still - h * tall));
  for (let i = wave.places - 1; i >= 0; i--) g.lineTo(x(i), floor(wave.depth[i]));
  g.fill();
  g.strokeStyle = "#257de0";
  g.lineWidth = 2;
  g.beginPath();
  surface.forEach((h, i) => g.lineTo(x(i), still - h * tall));
  g.stroke();
  g.strokeStyle = ink;
  g.beginPath();
  wave.depth.forEach((d, i) => g.lineTo(x(i), floor(d)));
  g.stroke();
  g.fillStyle = "#f47230";
  g.fillRect(x(wave.places - 1) - 3, still - 16, 6, 16);
  g.fillStyle = ink;
  g.fillText(`${((at * wave.every) / 60).toFixed(1)} minutes. Surface drawn far taller than it is.`, MARGIN, 12);
  g.fillText("fault", x(wave.places / 3) - 12, height - 6);
  g.textAlign = "right";
  g.fillText(`shore, ${KM} km`, width - MARGIN, height - 6);
}

function drawShore() {
  const { g, width, height, ink } = context(shore);
  const x = (i) => MARGIN + (i / (wave.frames - 1)) * (width - 2 * MARGIN);
  const most = Math.max(0.2, ...wave.shore.map(Math.abs));
  const y = (h) => height / 2 + 6 - (h / most) * (height / 2 - 18);
  g.strokeStyle = ink;
  g.globalAlpha = 0.4;
  g.beginPath();
  g.moveTo(MARGIN, y(0));
  g.lineTo(width - MARGIN, y(0));
  g.moveTo(x(at), 16);
  g.lineTo(x(at), height - 4);
  g.stroke();
  g.globalAlpha = 1;
  g.strokeStyle = "#257de0";
  g.lineWidth = 2;
  g.beginPath();
  wave.shore.forEach((h, i) => g.lineTo(x(i), y(h)));
  g.stroke();
  g.fillStyle = ink;
  g.fillText(`Water level at the shore, over ${SECONDS / 60} minutes (±${most.toFixed(1)} m)`, MARGIN, 12);
}

function draw() {
  drawSea();
  drawShore();
}

function update() {
  solve();
  const high = Math.max(...wave.shore);
  const low = Math.min(...wave.shore);
  const first = wave.shore.findIndex((h) => Math.abs(h) > 0.1 * Math.max(high, -low));
  readouts(root.querySelector(".numbers"), [
    ["The wave arrives after", `${((first * wave.every) / 60).toFixed(0)} minutes`],
    ["First the sea", wave.shore[first] < 0 ? "withdraws" : "rises"],
    ["Highest at the shore", `${high.toFixed(2)} m`],
    ["Lowest", `${low.toFixed(2)} m`],
  ]);
  knob.deep.nextElementSibling.value = `${knob.deep.value} m`;
  knob.shelf.nextElementSibling.value = `${knob.shelf.value} km`;
  knob.drop.nextElementSibling.value = `${Number(knob.drop.value).toFixed(1)} m`;
  root.dataset.high = high;
  root.dataset.first = first * wave.every;
  draw();
}

for (const i of Object.values(knob)) i.oninput = update;
const pause = root.querySelector("button.pause");
let moving = !matchMedia("(prefers-reduced-motion: reduce)").matches;
const label = () => (pause.textContent = moving ? "Pause" : "Play");
pause.onclick = () => {
  moving = !moving;
  label();
};
label();
solve();
redraw(root, update);
let last = 0;
requestAnimationFrame(function animate(now) {
  if (moving && now - last > 60 && root.getBoundingClientRect().bottom > 0) {
    last = now;
    at = (at + 1) % wave.frames;
    draw();
  }
  requestAnimationFrame(animate);
});
