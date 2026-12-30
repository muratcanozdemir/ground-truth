// Chapter 7: pushed wedges, as grains and as theory.
import { MARGIN, array, context, format, readouts, redraw, scaleBar, wasm } from "./common.js";

const RAD = Math.PI / 180;

// ---- Grains in a box ----

const box = document.querySelector(".sand-demo");
const rough = box.querySelector('input[data-name="base"]');
const canvas = box.querySelector("canvas.sand");
const run = box.querySelector("button.run");
// What one grain stands for.
const scenes = { box: { grain: 2e-3 }, mountain: { grain: 500 } };
let scene = "box";
let frame;
let pushing = false;
const END = 60;

function take(steps) {
  const at = wasm.sand_step(steps);
  const count = array(at, 2)[1];
  const out = array(at, 2 + 4 * count);
  frame = { wall: out[0], grains: out.slice(2) };
}

function start() {
  wasm.sand_start(Number(rough.value));
  take(0);
  draw();
}

/** The surface slope next to the wall: the best line through the column tops. */
function slope() {
  const top = new Array(48).fill(0);
  const g = frame.grains;
  for (let i = 0; i < g.length; i += 4) {
    const column = Math.floor(g[i] - frame.wall);
    if (column >= 0 && column < 48) top[column] = Math.max(top[column], g[i + 1] + g[i + 2]);
  }
  const mean = top.reduce((a, b) => a + b) / 48;
  const lean = top.reduce((a, h, i) => a + (i - 23.5) * (h - mean), 0);
  const spread = top.reduce((a, _, i) => a + (i - 23.5) ** 2, 0);
  return Math.atan(-lean / spread) / RAD;
}

function draw() {
  const { g, width, height, ink } = context(canvas);
  // The view travels with the wall and holds the working end of the box. The page may draw
  // before the canvas has its size: never a negative scale.
  const shown = 90;
  const unit = Math.max(0, (width - 2 * MARGIN) / shown);
  const left = frame.wall - 3;
  const floor = height - 40;
  const colours = ["#8c5a3c", "#e3c27e", "#b4533a", "#efe0b0", "#6d6d74"];
  const grains = frame.grains;
  for (let layer = 0; layer < 5; layer++) {
    g.fillStyle = colours[layer];
    g.beginPath();
    for (let i = 0; i < grains.length; i += 4) {
      if (grains[i + 3] !== layer) continue;
      if (grains[i] - left > shown) continue;
      const x = MARGIN + (grains[i] - left) * unit;
      const y = floor - grains[i + 1] * unit;
      g.moveTo(x, y);
      g.arc(x, y, grains[i + 2] * unit * 1.15, 0, 2 * Math.PI);
    }
    g.fill();
  }
  g.fillStyle = ink;
  g.fillRect(MARGIN + 3 * unit - 4, floor - 18 * unit, 4, 18 * unit);
  g.fillRect(MARGIN, floor, width - 2 * MARGIN, 2);
  // Marks on the floor, so that the wall can be seen to move.
  for (let at = Math.ceil(left / 10) * 10; at < left + shown; at += 10)
    g.fillRect(MARGIN + (at - left) * unit, floor + 2, 1, 6);
  const grain = scenes[scene].grain;
  scaleBar({ g, height, ink }, shown * grain, Math.max(unit, 1e-9) / grain);
  readouts(box.querySelector(".numbers"), [
    ["The wall has moved", format(frame.wall * grain, "m")],
    ["Surface slope near the wall", `${slope().toFixed(1)}°`],
    ["Grains", String(grains.length / 4)],
  ]);
  rough.nextElementSibling.value = rough.value;
  box.dataset.wall = frame.wall;
  box.dataset.slope = slope();
}

function animate() {
  if (!pushing) return;
  take(150);
  draw();
  if (frame.wall >= END) {
    pushing = false;
    run.textContent = "Push";
    return;
  }
  requestAnimationFrame(animate);
}

run.onclick = () => {
  pushing = !pushing;
  run.textContent = pushing ? "Stop" : "Push";
  if (pushing && frame.wall >= END) start();
  animate();
};
box.querySelector("button.finish").onclick = () => {
  pushing = false;
  run.textContent = "Push";
  take(Math.max(0, Math.round((END - frame.wall) / (0.2 * 0.004)) + 1));
  draw();
};
box.querySelector("button.reset").onclick = () => {
  pushing = false;
  run.textContent = "Push";
  start();
};
rough.oninput = () => {
  pushing = false;
  run.textContent = "Push";
  start();
};
for (const button of box.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    scene = button.dataset.scene;
    for (const b of box.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    draw();
  };
}
start();
redraw(box, draw);

// ---- Critical taper ----

const theory = document.querySelector(".taper-demo");
const knob = Object.fromEntries([...theory.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const picture = theory.querySelector("canvas.taper");
const presets = {
  board: { friction: 30, base: 17, dip: 0, pore: 0, cover: 0 },
  // Davis, Suppe and Dahlen: friction 1.03 within and 0.85 on the base.
  taiwan: { friction: 45.8, base: 40.4, dip: 6, pore: 0.7, cover: 0 },
  sea: { friction: 40, base: 28, dip: 4, pore: 0.8, cover: 1 },
};
let preset = "board";

function drawTaper() {
  const v = Object.fromEntries(Object.entries(knob).map(([name, input]) => [name, Number(input.value)]));
  const base = Math.min(v.base, v.friction);
  const cover = v.cover ? 0.42 : 0; // sea water over rock: 1030 / 2450
  const pore = Math.max(v.pore, cover);
  const slope = wasm.taper(v.friction * RAD, base * RAD, pore, pore, cover, v.dip * RAD) / RAD;
  const { g, width, height, ink } = context(picture);
  const dip = v.dip * RAD;
  const length = width - 2 * MARGIN;
  // True angles. The tip is on the right.
  const rise = Math.tan((slope + v.dip) * RAD) * length;
  const scale = Math.min(1, (height - 50) / Math.max(1, rise + Math.tan(dip) * length));
  const long = length * scale;
  const tip = { x: MARGIN + long, y: height - 24 - Math.tan(dip) * long };
  if (v.cover) {
    g.fillStyle = "#3b82c433";
    g.fillRect(MARGIN, 10, width - 2 * MARGIN, height - 34);
  }
  g.fillStyle = preset === "board" ? "#c9a45c" : "#d5622b88";
  g.beginPath();
  g.moveTo(MARGIN, height - 24);
  g.lineTo(tip.x, tip.y);
  g.lineTo(MARGIN, tip.y - Math.tan(slope * RAD) * long);
  g.fill();
  g.strokeStyle = ink;
  g.lineWidth = 3;
  g.beginPath();
  g.moveTo(MARGIN, height - 24);
  g.lineTo(tip.x, tip.y);
  g.stroke();
  g.fillStyle = ink;
  g.fillText("Angles true to life", MARGIN, height - 8);
  g.textAlign = "right";
  g.fillText("← pushed from the left", width - MARGIN, 12);

  readouts(theory.querySelector(".numbers"), [
    ["Surface slope α", `${slope.toFixed(1)}°`],
    ["Base dip β", `${v.dip.toFixed(1)}°`],
    ["Taper α + β", `${(slope + v.dip).toFixed(1)}°`],
  ]);
  for (const [name, input] of Object.entries(knob)) {
    if (input.type === "range") input.nextElementSibling.value = name === "pore" ? pore.toFixed(2) : `${(name === "base" ? base : v[name]).toFixed(1)}°`;
  }
  theory.dataset.slope = slope;
}

for (const button of theory.querySelectorAll("button[data-preset]")) {
  button.onclick = () => {
    preset = button.dataset.preset;
    for (const [name, value] of Object.entries(presets[preset])) {
      if (knob[name].type === "checkbox") knob[name].checked = !!value;
      else knob[name].value = value;
    }
    for (const b of theory.querySelectorAll("button[data-preset]")) b.setAttribute("aria-pressed", b === button);
    drawTaper();
  };
}
for (const i of Object.values(knob)) i.oninput = drawTaper;
redraw(theory, drawTaper);
