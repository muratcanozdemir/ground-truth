// Chapter 2: shear waves in layered ground, and in a cross-section.
import { MARGIN, array, context, format, readouts, redraw, scaleBar, wasm } from "./common.js";

// ---- Layered ground, shaken at one frequency ----

const scenes = {
  site: { depth: 30, speed: 200, density: 1800, rockDensity: 2200, ground: "#c9a45c" },
  basin: { depth: 1500, speed: 900, density: 2100, rockDensity: 2600, ground: "#d5622b" },
};
const column = document.querySelector(".column-demo");
const input = Object.fromEntries([...column.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [sketch, spectrum] = ["sketch", "spectrum"].map((c) => column.querySelector(`canvas.${c}`));
const SPAN = 5; // The spectrum runs to this many resonant frequencies of the plain layer.
let scene = "site";
let state;
let phase = 0;

function solve() {
  const s = scenes[scene];
  const value = (name) => Number(input[name].value);
  const [ratio, contrast, damping, top, storeys] = ["frequency", "contrast", "damping", "top", "storeys"].map(value);
  const f0 = s.speed / (4 * s.depth);
  // The contrast is soil's impedance over rock's; it fixes the rock's speed.
  const rockSpeed = (s.density * s.speed) / (s.rockDensity * contrast);
  const at = wasm.site(
    s.depth / 3, s.speed * top, (2 * s.depth) / 3, s.speed,
    s.density, damping, rockSpeed, s.rockDensity, ratio * f0, SPAN * f0,
  );
  const out = array(at, 1 + 300 + 202);
  const frequency = ratio * f0;
  // A rough rule: a framed building's period is a tenth of a second per storey.
  const own = 10 / storeys;
  return {
    ...s, ratio, f0, frequency, rockSpeed, top, storeys, own,
    amplification: out[0],
    spectrum: out.slice(1, 301),
    re: out.slice(301, 402),
    im: out.slice(402, 503),
    building: scene === "site" ? wasm.building(frequency / own, 0.05) : 0,
  };
}

function drawColumn() {
  const s = state;
  const { g, width, height, ink } = context(sketch);
  const ground = height * 0.34;
  const bottom = height - 24;
  const middle = width / 2;
  const depthY = (i) => ground + (i / 100) * (bottom - ground);
  // Sideways motion: 18 pixels for the motion of bare rock, less if it would not fit.
  const largest = Math.max(...s.re.map((re, i) => Math.hypot(re, s.im[i])), 1);
  const gain = Math.min(18, (width * 0.3) / largest);
  const sway = (i) => gain * (s.re[i] * Math.cos(phase) - s.im[i] * Math.sin(phase));
  const half = width * 0.18;
  g.fillStyle = `${s.ground}66`;
  g.beginPath();
  for (let i = 0; i <= 100; i++) g.lineTo(middle - half + sway(i), depthY(i));
  for (let i = 100; i >= 0; i--) g.lineTo(middle + half + sway(i), depthY(i));
  g.fill();
  if (s.top !== 1) {
    g.fillStyle = `${s.ground}55`;
    g.beginPath();
    for (let i = 0; i <= 33; i++) g.lineTo(middle - half + sway(i), depthY(i));
    for (let i = 33; i >= 0; i--) g.lineTo(middle + half + sway(i), depthY(i));
    g.fill();
  }
  // The rock, moving as it would if it were bare, less what the soil gives back.
  g.fillStyle = "#77777788";
  g.fillRect(middle - half + sway(100), bottom, 2 * half, height - bottom);
  // A line that was upright, and the layer's rest position.
  g.strokeStyle = ink;
  g.lineWidth = 3;
  g.beginPath();
  for (let i = 0; i <= 100; i++) g.lineTo(middle + sway(i), depthY(i));
  g.stroke();
  g.lineWidth = 1;
  g.globalAlpha = 0.4;
  g.setLineDash([4, 4]);
  g.beginPath();
  g.moveTo(middle, ground - 10);
  g.lineTo(middle, bottom);
  g.stroke();
  g.setLineDash([]);
  g.globalAlpha = 1;
  if (scene === "site") {
    // The building, one mass on one spring, leaning with its own response.
    const tall = Math.min(ground - 18, 8 + 3.5 * s.storeys);
    const lean = Math.min(width * 0.12, sway(0) * s.building);
    g.fillStyle = "#808080";
    g.beginPath();
    g.moveTo(middle - 26 + sway(0), ground);
    g.lineTo(middle + 26 + sway(0), ground);
    g.lineTo(middle + 26 + lean, ground - tall);
    g.lineTo(middle - 26 + lean, ground - tall);
    g.fill();
  }
  g.fillStyle = ink;
  g.fillText(`${format(s.depth, "m")} of ${scene === "site" ? "soft soil" : "sediment"}, ${format(s.speed, "m/s")}`, MARGIN, ground + 14);
  g.fillText(`rock, ${format(s.rockSpeed, "m/s")}`, MARGIN, height - 8);
}

function drawSpectrum() {
  const s = state;
  const { g, width, height, ink } = context(spectrum);
  const roof = scene === "site" ? Array.from(s.spectrum, (a, i) => a * wasm.building(((SPAN * s.f0 * (i + 1)) / 300) / s.own, 0.05)) : [];
  const most = Math.max(...s.spectrum, ...roof, 2);
  const x = (ratio) => MARGIN + (ratio / SPAN) * (width - 2 * MARGIN);
  const y = (a) => height - 20 - (a / most) * (height - 38);
  const line = (values, colour, dash = []) => {
    g.strokeStyle = colour;
    g.lineWidth = 2;
    g.setLineDash(dash);
    g.beginPath();
    values.forEach((a, i) => g.lineTo(x((SPAN * (i + 1)) / 300), y(a)));
    g.stroke();
    g.setLineDash([]);
  };
  line([...s.spectrum], s.ground);
  if (roof.length) line(roof, "#3b82c4", [6, 3]);
  g.strokeStyle = ink;
  g.lineWidth = 1;
  g.globalAlpha = 0.4;
  g.beginPath();
  g.moveTo(MARGIN, y(1));
  g.lineTo(width - MARGIN, y(1));
  g.stroke();
  g.globalAlpha = 1;
  g.beginPath();
  g.moveTo(x(s.ratio), 14);
  g.lineTo(x(s.ratio), height - 20);
  g.stroke();
  g.fillStyle = ink;
  g.fillText(`Amplification over bare rock (solid)${roof.length ? ", and at the roof (dashed)" : ""}. Peak ${most.toFixed(1)}`, MARGIN, 11);
  for (let r = 1; r <= SPAN; r++) g.fillText(format(r * s.f0, "Hz"), x(r) - (r === SPAN ? 46 : 12), height - 5);
}

function updateColumn() {
  state = solve();
  const s = state;
  const numbers = [
    ["Resonance of the plain layer V/4H", format(s.f0, "Hz")],
    ["Shaking frequency", format(s.frequency, "Hz")],
    ["Surface over bare rock", `× ${s.amplification.toFixed(2)}`],
  ];
  if (scene === "site") {
    numbers.push(["The building's own frequency", format(s.own, "Hz")]);
    numbers.push(["Roof over bare rock", `× ${(s.amplification * s.building).toFixed(2)}`]);
  }
  readouts(column.querySelector(".numbers"), numbers);
  input.frequency.nextElementSibling.value = `${s.ratio.toFixed(2)} × V/4H`;
  input.contrast.nextElementSibling.value = input.contrast.value;
  input.damping.nextElementSibling.value = `${(100 * Number(input.damping.value)).toFixed(0)} %`;
  input.top.nextElementSibling.value = `× ${Number(input.top.value).toFixed(2)}`;
  input.storeys.nextElementSibling.value = input.storeys.value;
  input.storeys.closest("label").hidden = scene !== "site";
  column.dataset.amplification = s.amplification;
  column.dataset.f0 = s.f0;
  drawColumn();
  drawSpectrum();
}

for (const button of column.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    scene = button.dataset.scene;
    for (const b of column.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    updateColumn();
  };
}
for (const i of Object.values(input)) i.oninput = updateColumn;
column.querySelector("button.resonate").onclick = () => {
  const best = state.spectrum.indexOf(Math.max(...state.spectrum.slice(0, 150)));
  input.frequency.value = (SPAN * (best + 1)) / 300;
  updateColumn();
};
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const pause = column.querySelector("button.pause");
let moving = !still;
const label = () => (pause.textContent = moving ? "Pause" : "Animate");
pause.onclick = () => {
  moving = !moving;
  label();
};
label();
redraw(column, updateColumn);

// ---- The cross-section ----

const WIDE = 240;
const DEEP = 120;
const places = {
  channel: { cell: 1, rock: 800 },
  valley: { cell: 250, rock: 3200 },
};
const section = document.querySelector(".field-demo");
const knob = Object.fromEntries([...section.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const canvas = section.querySelector("canvas.field");
const shake = section.querySelector("canvas.shake");
const picture = new OffscreenCanvas(WIDE, DEEP);
let place = "channel";
let source = { x: 120, y: 100 };
let running = !still;
let frame = { time: 0, now: new Float64Array(WIDE * DEEP), shaking: new Float64Array(WIDE) };
const STOP = 420;

function step(count) {
  const at = wasm.field_step(count);
  const out = array(at, 1 + WIDE * DEEP + WIDE);
  frame = { time: out[0], now: out.slice(1, 1 + WIDE * DEEP), shaking: out.slice(1 + WIDE * DEEP) };
}

function start() {
  wasm.field_start(Number(knob.speed.value), Number(knob.width.value), Number(knob.depth.value), source.x, source.y);
  step(0);
  drawField();
}

function drawField() {
  const image = picture.getContext("2d").createImageData(WIDE, DEEP);
  const speed = Number(knob.speed.value);
  const halfWidth = Number(knob.width.value);
  const depth = Number(knob.depth.value);
  for (let i = 0; i < WIDE * DEEP; i++) {
    const x = i % WIDE;
    const y = Math.floor(i / WIDE);
    const soft = speed < 1 && ((x - WIDE / 2) / halfWidth) ** 2 + (y / depth) ** 2 < 1;
    // Orange one way, blue the other, which stays readable without red and green.
    const v = Math.max(-1, Math.min(1, frame.now[i] * 25));
    const base = soft ? [214, 196, 160] : [200, 200, 204];
    const tint = v > 0 ? [213, 98, 43] : [36, 104, 190];
    const t = Math.abs(v);
    image.data.set([...base.map((c, k) => c + (tint[k] - c) * t), 255], 4 * i);
  }
  picture.getContext("2d").putImageData(image, 0, 0);

  const { cell, rock } = places[place];
  const { g, width, height, ink } = context(canvas);
  const inner = width - 2 * MARGIN;
  canvas.style.height = `${Math.round(inner / 2 + 34)}px`;
  g.drawImage(picture, MARGIN, 0, inner, inner / 2);
  g.fillStyle = ink;
  g.beginPath();
  g.arc(MARGIN + (source.x / WIDE) * inner, (source.y / DEEP) * (inner / 2), 4, 0, 2 * Math.PI);
  g.fill();
  scaleBar({ g, height, ink }, WIDE * cell, inner / (WIDE * cell));
  g.textAlign = "right";
  g.fillText(`${format((frame.time * cell) / rock, "s")} after the start`, width - MARGIN, height - 8);

  const plot = context(shake);
  const most = Math.max(...frame.shaking, 0.05);
  plot.g.beginPath();
  frame.shaking.forEach((v, x) =>
    plot.g.lineTo(MARGIN + (x / (WIDE - 1)) * (plot.width - 2 * MARGIN), plot.height - 4 - (v / most) * (plot.height - 24)),
  );
  plot.g.strokeStyle = "#d5622b";
  plot.g.lineWidth = 2;
  plot.g.stroke();
  plot.g.fillText("Strongest shaking so far, along the surface", MARGIN, 11);

  readouts(section.querySelector(".numbers"), [
    ["Speed in rock / in the soft ground", `${format(rock, "m/s")} / ${format(rock * speed, "m/s")}`],
    ["Width of the soft ground", format(2 * halfWidth * cell, "m")],
    ["Main frequency of the pulse", format(rock / (cell * 24), "Hz")],
  ]);
  for (const [name, i] of Object.entries(knob))
    i.nextElementSibling.value = name === "speed" ? `× ${Number(i.value).toFixed(2)}` : format((name === "width" ? 2 : 1) * Number(i.value) * cell, "m");
  section.dataset.time = frame.time;
  section.dataset.middle = frame.shaking[WIDE / 2];
}

function animate() {
  if (moving && column.getBoundingClientRect().bottom > 0) {
    phase = (phase + 0.09) % (2 * Math.PI);
    drawColumn();
  }
  if (running && frame.time < STOP) {
    step(3);
    drawField();
  }
  requestAnimationFrame(animate);
}

for (const button of section.querySelectorAll("button[data-place]")) {
  button.onclick = () => {
    place = button.dataset.place;
    for (const b of section.querySelectorAll("button[data-place]")) b.setAttribute("aria-pressed", b === button);
    drawField();
  };
}
for (const i of Object.values(knob)) i.oninput = start;
canvas.onclick = (event) => {
  const { left, top, width } = canvas.getBoundingClientRect();
  const inner = width - 2 * MARGIN;
  source = {
    x: Math.round(Math.max(0, Math.min(1, (event.clientX - left - MARGIN) / inner)) * (WIDE - 1)),
    y: Math.round(Math.max(0, Math.min(1, (event.clientY - top) / (inner / 2))) * (DEEP - 1)),
  };
  running = true;
  start();
};
section.querySelector("button.send").onclick = () => {
  running = true;
  start();
};
section.querySelector("button.finish").onclick = () => {
  running = false;
  step(Math.max(0, (STOP - frame.time) / 0.5));
  drawField();
};
start();
redraw(section, drawField);
requestAnimationFrame(animate);
