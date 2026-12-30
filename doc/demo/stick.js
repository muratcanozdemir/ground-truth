// Chapter 4: a block dragged through a spring, with rate-and-state friction.
import { MARGIN, array, context, format, readouts, redraw, wasm } from "./common.js";

const scenes = {
  joint: { a: 0.012, distance: 1e-5, normal: 5e6, drive: 1e-6, damping: 1.25e7 },
  fault: { a: 0.012, distance: 0.05, normal: 50e6, drive: 1.1e-9, damping: 4.3e6 },
};
const root = document.querySelector(".stick-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [sketch, force, speed] = ["sketch", "force", "speed"].map((c) => root.querySelector(`canvas.${c}`));
const N = 800;
let scene = "joint";
let run;
let at = 0; // the playhead, in slices

function duration(seconds) {
  const year = 3.156e7;
  if (seconds >= year) return `${Number((seconds / year).toPrecision(3))} years`;
  if (seconds >= 86400) return `${Number((seconds / 86400).toPrecision(3))} days`;
  if (seconds >= 3600) return `${Number((seconds / 3600).toPrecision(3))} hours`;
  if (seconds >= 120) return `${Number((seconds / 60).toPrecision(3))} minutes`;
  return format(seconds, "s");
}

function solve() {
  const s = scenes[scene];
  const excess = Number(knob.excess.value);
  const ratio = Number(knob.stiffness.value);
  // Long enough for several cycles.
  const total = (130 * s.distance) / (ratio * s.drive);
  const out = array(
    wasm.stick(s.a, s.a + excess, s.distance, s.normal, ratio, s.drive, s.damping, total),
    4 + 2 * N,
  );
  run = {
    ...s, excess, ratio, total,
    critical: out[0],
    events: out[1],
    interval: out[2],
    slip: out[3],
    friction: out.slice(4, 4 + N),
    speed: out.slice(4 + N),
  };
}

/** The block, the spring and the hand that pulls, at the playhead. */
function drawSketch() {
  const { g, width, height, ink } = context(sketch);
  const i = Math.floor(at);
  const stiffness = run.ratio * run.critical;
  // How far the pulling end and the block have gone, m. The spring holds the difference.
  const pulled = (run.drive * run.total * (i + 1)) / N;
  const stretch = (j) => (run.friction[j] * run.normal) / stiffness;
  const usual = Math.max(...run.friction) * run.normal / stiffness - Math.min(...run.friction) * run.normal / stiffness;
  const block = pulled - (stretch(i) - stretch(0));
  // A jump of one cycle spans a tenth of the picture.
  const cycle = Math.max(run.slip, usual, 8 * run.distance);
  const unit = (0.1 * width) / cycle;
  const floor = height - 24;
  const x = 40 + ((block * unit) % (width * 0.45));
  const hand = x + 70 + width * 0.18 + (stretch(i) - run.friction[0] * run.normal / stiffness) * unit;
  g.fillStyle = scene === "joint" ? "#808080" : "#d5622b";
  g.fillRect(x, floor - 44, 70, 44);
  g.beginPath();
  g.moveTo(x + 70, floor - 22);
  const coils = 14;
  for (let c = 1; c < coils; c++) g.lineTo(x + 70 + ((hand - x - 70) * c) / coils, floor - 22 + (c % 2 ? -9 : 9));
  g.lineTo(hand, floor - 22);
  g.stroke();
  g.fillStyle = ink;
  g.beginPath();
  g.arc(hand, floor - 22, 6, 0, 2 * Math.PI);
  g.fill();
  g.fillRect(MARGIN, floor, width - 2 * MARGIN, 2);
  // Ticks on the ground, so that motion can be seen against them.
  for (let t = MARGIN; t < width - MARGIN; t += width / 40) g.fillRect(t, floor + 2, 1, 6);
  const fast = run.speed[i] > 100 * run.drive;
  g.fillStyle = fast ? "#d1495b" : ink;
  g.fillText(`${fast ? "slipping" : "stuck, or creeping"} at ${duration((run.total * (i + 1)) / N)}`, MARGIN, 14);
}

function drawPlot(canvas, values, title, colour, low, high) {
  const { g, width, height, ink } = context(canvas);
  const x = (i) => MARGIN + (i / (N - 1)) * (width - 2 * MARGIN);
  const y = (v) => height - 8 - ((v - low) / (high - low || 1)) * (height - 28);
  g.strokeStyle = colour;
  g.lineWidth = 2;
  g.beginPath();
  values.forEach((v, i) => g.lineTo(x(i), y(v)));
  g.stroke();
  g.strokeStyle = ink;
  g.lineWidth = 1;
  g.beginPath();
  g.moveTo(x(at), 16);
  g.lineTo(x(at), height - 4);
  g.stroke();
  g.fillText(title, MARGIN, 11);
}

function draw() {
  drawSketch();
  const low = Math.min(...run.friction);
  const high = Math.max(...run.friction);
  const pad = Math.max(0.002, (high - low) * 0.1);
  drawPlot(force, [...run.friction], `Spring stress over normal stress, ${low.toFixed(3)} to ${high.toFixed(3)}`, "#3b82c4", low - pad, high + pad);
  const logs = Array.from(run.speed, (v) => Math.log10(Math.max(v / run.drive, 1e-4)));
  drawPlot(speed, logs, `Sliding speed (logarithmic scale), fastest ${format(Math.max(...run.speed), "m/s")}`, "#d5622b", -4, Math.max(2, ...logs));
}

function update() {
  solve();
  at = Math.min(at, N - 1);
  readouts(root.querySelector(".numbers"), [
    ["Sudden slips in this run", String(run.events)],
    ["Time between the last two", run.interval ? duration(run.interval) : "–"],
    ["Distance of the last slip", run.events ? format(run.slip, "m") : "–"],
    ["The pull moves at", scene === "fault" ? `${(run.drive * 3.156e10).toFixed(0)} mm a year` : format(run.drive, "m/s")],
  ]);
  knob.stiffness.nextElementSibling.value = `${run.ratio.toFixed(2)} × critical`;
  knob.excess.nextElementSibling.value = `${run.excess > 0 ? "+" : ""}${run.excess.toFixed(4)}`;
  root.dataset.events = run.events;
  root.dataset.interval = run.interval;
  draw();
}

for (const button of root.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    scene = button.dataset.scene;
    for (const b of root.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    update();
  };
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
redraw(root, update);
requestAnimationFrame(function animate() {
  if (moving && root.getBoundingClientRect().bottom > 0) {
    at = (at + 1) % N;
    draw();
  }
  requestAnimationFrame(animate);
});
