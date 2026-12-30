// Chapter 8: creep, and convection.
import { MARGIN, array, context, format, readouts, redraw, wasm } from "./common.js";

// ---- Creep ----

const bodies = {
  // Times in days for the concrete, in years for the mantle.
  concrete: { maxwell: 2500, delayed: 1.2, kelvin: 120, modulus: 30e9, stress: 8e6, span: 1800, off: 900, unit: "days" },
  mantle: { maxwell: 450, delayed: 0.3, kelvin: 60, modulus: 70e9, stress: 30e6, span: 3600, off: 1800, unit: "years" },
};
const creeping = document.querySelector(".creep-demo");
const held = creeping.querySelector('input[data-name="off"]');
const graph = creeping.querySelector("canvas.creep");
let body = "concrete";

function updateCreep() {
  const b = bodies[body];
  const off = Number(held.value) * b.span;
  const strain = [...array(wasm.creep(b.maxwell, b.delayed, b.kelvin, off, b.span), 301)];
  const elastic = b.stress / b.modulus;
  const { g, width, height, ink } = context(graph);
  const most = Math.max(...strain);
  const x = (t) => MARGIN + (t / b.span) * (width - 2 * MARGIN);
  const y = (s) => height - 20 - (s / most) * (height - 40);
  g.fillStyle = "#77777733";
  g.fillRect(x(0), 18, x(off) - x(0), height - 38);
  g.strokeStyle = "#d5622b";
  g.lineWidth = 2.5;
  g.beginPath();
  g.moveTo(x(0), y(0));
  strain.forEach((s, i) => g.lineTo(x((b.span * i) / 300), y(s)));
  g.stroke();
  g.strokeStyle = ink;
  g.lineWidth = 1;
  g.beginPath();
  g.moveTo(MARGIN, y(0));
  g.lineTo(width - MARGIN, y(0));
  g.stroke();
  g.fillStyle = ink;
  g.fillText("Strain against time. Shaded: the load is on", MARGIN, 11);
  g.fillText("0", MARGIN, height - 5);
  g.textAlign = "right";
  g.fillText(`${b.span.toLocaleString("en")} ${b.unit}`, width - MARGIN, height - 5);
  const atOff = Math.min(300, Math.floor((off / b.span) * 300 - 1e-9));
  readouts(creeping.querySelector(".numbers"), [
    ["At once", format(elastic * 1e6, "µm/m").replace(" µm/m", " millionths")],
    ["Just before unloading", `${strain[atOff].toFixed(2)} × that`],
    ["Left at the end", `${strain[300].toFixed(2)} × that`],
    ["Maxwell time η/E", `${b.maxwell.toLocaleString("en")} ${b.unit}`],
  ]);
  held.nextElementSibling.value = `${Math.round(off).toLocaleString("en")} ${b.unit}`;
  creeping.dataset.left = strain[300];
  creeping.dataset.peak = most;
}

for (const button of creeping.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    body = button.dataset.scene;
    for (const b of creeping.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    updateCreep();
  };
}
held.oninput = updateCreep;
redraw(creeping, updateCreep);

// ---- Convection ----

const N = 48;
const SIDE = N + 1;
const root = document.querySelector(".convect-demo");
const rayleigh = root.querySelector('input[data-name="rayleigh"]');
const field = root.querySelector("canvas.convect");
const play = root.querySelector("button.run");
const picture = new OffscreenCanvas(SIDE, SIDE);
let running = !matchMedia("(prefers-reduced-motion: reduce)").matches;
let frame;
let tracers = Array.from({ length: 250 }, (_, i) => ({ x: (i * 0.618034) % 1, y: (i * 0.414214) % 1 }));

function take(steps) {
  const at = wasm.convect_step(steps);
  const out = array(at, 4 + 3 * SIDE * SIDE);
  frame = {
    time: out[0], nusselt: out[1], speed: out[2], change: out[3],
    temperature: out.slice(4, 4 + SIDE * SIDE),
    velocity: out.slice(4 + SIDE * SIDE),
  };
}

/** Moves the tracers along with the flow, over as long as the last steps took. */
function carry(dt) {
  for (const p of tracers) {
    const n = 2 * (Math.round(p.y * N) * SIDE + Math.round(p.x * N));
    p.x = Math.min(1, Math.max(0, p.x + frame.velocity[n] * dt));
    p.y = Math.min(1, Math.max(0, p.y + frame.velocity[n + 1] * dt));
  }
}

function drawField() {
  const image = picture.getContext("2d").createImageData(SIDE, SIDE);
  for (let j = 0; j < SIDE; j++) {
    for (let i = 0; i < SIDE; i++) {
      // Cold blue, through pale, to hot orange. Row 0 is the bottom.
      const t = Math.max(0, Math.min(1, frame.temperature[j * SIDE + i]));
      const [from, to, k] = t < 0.5 ? [[36, 104, 190], [232, 228, 220], 2 * t] : [[232, 228, 220], [213, 98, 43], 2 * t - 1];
      image.data.set([...from.map((c, n) => c + (to[n] - c) * k), 255], 4 * ((N - j) * SIDE + i));
    }
  }
  picture.getContext("2d").putImageData(image, 0, 0);
  const { g, width, height, ink } = context(field);
  const size = Math.max(0, Math.min(width - 2 * MARGIN, height - 4));
  const left = (width - size) / 2;
  g.drawImage(picture, left, 0, size, size);
  g.fillStyle = "#222222aa";
  for (const p of tracers) g.fillRect(left + p.x * size - 1, (1 - p.y) * size - 1, 2.5, 2.5);
  g.fillStyle = ink;
  g.fillText("cold", MARGIN, 12);
  g.fillText("hot", MARGIN, size - 4);

  const ra = 10 ** Number(rayleigh.value);
  readouts(root.querySelector(".numbers"), [
    ["Rayleigh number", Math.round(ra).toLocaleString("en")],
    ["Heat carried, over conduction alone (Nu)", frame.nusselt.toFixed(2)],
    ["Typical speed (rms)", frame.speed.toFixed(1)],
    ["State", frame.change < 0.01 ? "steady" : "changing"],
  ]);
  rayleigh.nextElementSibling.value = Math.round(ra).toLocaleString("en");
  root.dataset.nusselt = frame.nusselt;
  root.dataset.speed = frame.speed;
  root.dataset.time = frame.time;
}

function start() {
  wasm.convect_start(10 ** Number(rayleigh.value));
  take(0);
  drawField();
}

function animate() {
  if (running && root.getBoundingClientRect().bottom > 0 && root.getBoundingClientRect().top < innerHeight) {
    const before = frame.time;
    take(12);
    carry(frame.time - before);
    drawField();
  }
  requestAnimationFrame(animate);
}

const label = () => (play.textContent = running ? "Pause" : "Run");
play.onclick = () => {
  running = !running;
  label();
};
label();
root.querySelector("button.finish").onclick = () => {
  running = false;
  label();
  // Until it settles, within reason.
  for (let i = 0; i < 60; i++) {
    take(500);
    if (frame.change < 0.01) break;
  }
  drawField();
};
rayleigh.oninput = start;
start();
redraw(root, drawField);
requestAnimationFrame(animate);
