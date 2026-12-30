// Chapter 5: water in the pores.
import { MARGIN, array, context, format, readouts, redraw, wasm } from "./common.js";

const YEAR = 3.156e7;
const N = 121;

function duration(seconds) {
  if (seconds >= YEAR) return `${Number((seconds / YEAR).toPrecision(3))} years`;
  if (seconds >= 86400) return `${Number((seconds / 86400).toPrecision(3))} days`;
  if (seconds >= 3600) return `${Number((seconds / 3600).toPrecision(3))} hours`;
  return `${Number(seconds.toPrecision(3))} s`;
}

/** Wires a row of scene buttons. */
function scenes(root, pick) {
  for (const button of root.querySelectorAll("button[data-scene]")) {
    button.onclick = () => {
      for (const b of root.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
      pick(button.dataset.scene);
    };
  }
}

/** Steps a time slider along while playing. */
function player(root, slider, update) {
  const button = root.querySelector("button.play");
  let playing = false;
  const step = () => {
    if (!playing) return;
    slider.value = Number(slider.value) + 1;
    update();
    if (Number(slider.value) >= N - 1) {
      playing = false;
      button.textContent = "Play";
    } else {
      setTimeout(step, 60);
    }
  };
  button.onclick = () => {
    playing = !playing;
    button.textContent = playing ? "Pause" : "Play";
    if (playing && Number(slider.value) >= N - 1) slider.value = 0;
    step();
  };
}

// ---- A loaded clay layer ----

const clays = {
  layer: { thick: 5, c: 2 / YEAR, soft: 5e-7, load: 100e3 },
  basin: { thick: 500, c: 2 / YEAR, soft: 5e-8, load: 2e6 },
};
const clay = document.querySelector(".clay-demo");
const when = clay.querySelector('input[data-name="time"]');
const ramp = clay.querySelector('input[data-name="ramp"]');
const both = clay.querySelector('input[data-name="both"]');
const ground = clay.querySelector("canvas.ground");
const curve = clay.querySelector("canvas.curve");
let kind = "layer";
let solved = { key: "" };

function updateClay() {
  const key = `${both.checked} ${ramp.value}`;
  if (solved.key !== key) {
    const out = array(wasm.consolidation(both.checked ? 1 : 0, Number(ramp.value)), 2 * N + N * 101);
    solved = { key, times: out.slice(0, N), settled: out.slice(N, 2 * N), profiles: out.slice(2 * N) };
  }
  const s = clays[kind];
  const i = Number(when.value);
  const tv = solved.times[i];
  const profile = solved.profiles.subarray(i * 101, (i + 1) * 101);
  const settled = solved.settled[i];
  const final = s.soft * s.load * s.thick;
  const seconds = (tv * s.thick ** 2) / s.c;

  const { g, width, height, ink } = context(ground);
  const top = height * 0.3;
  const bottom = height - 16;
  const sink = 24 * settled;
  const left = width * 0.22;
  const right = width * 0.78;
  // Clay, then the fill on it, then standpipes showing the water pressure at five depths.
  g.fillStyle = "#b08d6a66";
  g.fillRect(MARGIN, top + sink, width - 2 * MARGIN, bottom - top - sink);
  g.fillStyle = "#808080";
  const rise = Number(ramp.value) > 0 ? Math.min(1, tv / Number(ramp.value)) : 1;
  g.beginPath();
  g.moveTo(left - 40, top + sink);
  g.lineTo(left, top + sink - 26 * rise);
  g.lineTo(right, top + sink - 26 * rise);
  g.lineTo(right + 40, top + sink);
  g.fill();
  g.fillStyle = "#c9a45c";
  g.fillRect(MARGIN, bottom, width - 2 * MARGIN, both.checked ? 12 : 0);
  g.fillStyle = ink;
  if (!both.checked) g.fillRect(MARGIN, bottom, width - 2 * MARGIN, 3);
  for (let k = 1; k <= 5; k++) {
    const depth = k / 5.5;
    const x = left + ((right - left) * (k - 0.5)) / 5;
    const y = top + sink + depth * (bottom - top - sink);
    const head = profile[Math.round(depth * 100)] * (y - 14);
    g.fillStyle = "#3b82c4";
    g.fillRect(x - 3, y - head, 6, head);
    g.strokeStyle = ink;
    g.strokeRect(x - 3, 14, 6, y - 14);
    g.beginPath();
    g.arc(x, y, 4, 0, 2 * Math.PI);
    g.fill();
  }
  g.fillStyle = ink;
  g.fillText("Blue: how high the excess pore pressure would push water up a pipe", MARGIN, 10);
  g.fillText(both.checked ? "sand below: drains" : "rock below: sealed", MARGIN, bottom - 4);

  const plot = context(curve);
  const x = (j) => MARGIN + (j / (N - 1)) * (plot.width - 2 * MARGIN);
  const y = (u) => 18 + u * (plot.height - 24);
  plot.g.strokeStyle = "#b08d6a";
  plot.g.lineWidth = 2;
  plot.g.beginPath();
  solved.settled.forEach((u, j) => plot.g.lineTo(x(j), y(u)));
  plot.g.stroke();
  plot.g.beginPath();
  plot.g.arc(x(i), y(settled), 5, 0, 2 * Math.PI);
  plot.g.fill();
  plot.g.fillText("Settlement against time (each step along is the same factor in time)", MARGIN, 11);

  readouts(clay.querySelector(".numbers"), [
    ["Layer", format(s.thick, "m")],
    ["Time since loading began", duration(seconds)],
    ["Settlement so far", format(final * settled, "m")],
    ["Final settlement", format(final, "m")],
  ]);
  when.nextElementSibling.value = `Tv = ${tv.toPrecision(2)}`;
  ramp.nextElementSibling.value = Number(ramp.value) ? `Tv = ${ramp.value}` : "at once";
  clay.dataset.settled = settled;
  clay.dataset.seconds = seconds;
}

scenes(clay, (name) => {
  kind = name;
  updateClay();
});
for (const i of [when, ramp, both]) i.oninput = updateClay;
player(clay, when, updateClay);
redraw(clay, updateClay);

// ---- Pressure from a well, and a fault ----

const wells = {
  dam: { distance: 20, c: 1e-3, stress: 200e3, names: ["reservoir face", "weak seam"] },
  fault: { distance: 3000, c: 0.3, stress: 50e6, names: ["injection well", "fault"] },
};
const well = document.querySelector(".well-demo");
const at = well.querySelector('input[data-name="time"]');
const close = well.querySelector('input[data-name="close"]');
const push = well.querySelector('input[data-name="push"]');
const line = well.querySelector("canvas.line");
let site = "dam";
let flow;

function updateWell() {
  if (!flow) {
    const out = array(wasm.injection(), 2 * N + N * 401);
    flow = { times: out.slice(0, N), there: out.slice(N, 2 * N), profiles: out.slice(2 * N) };
  }
  const s = wells[site];
  const i = Number(at.value);
  const profile = flow.profiles.subarray(i * 401, (i + 1) * 401);
  const seconds = (flow.times[i] * s.distance ** 2) / s.c;
  // Shear stress as a share of strength before, and pressure put in as a share of effective stress.
  const [ready, forced] = [Number(close.value), Number(push.value)];
  const needed = (1 - ready) / forced;
  const first = flow.there.findIndex((p) => p >= needed);
  const used = ready / (1 - forced * flow.there[i]);
  const slipped = used >= 1;

  const { g, width, height, ink } = context(line);
  const x = (z) => MARGIN + (z / 4) * (width - 2 * MARGIN);
  const base = height * 0.62;
  g.fillStyle = "#77777733";
  g.fillRect(MARGIN, 18, width - 2 * MARGIN, base - 18);
  g.fillStyle = "#3b82c466";
  g.beginPath();
  g.moveTo(x(0), base);
  profile.forEach((p, k) => g.lineTo(x(k / 100), base - p * (base - 34)));
  g.lineTo(x(4), base);
  g.fill();
  g.strokeStyle = ink;
  g.setLineDash([4, 4]);
  g.beginPath();
  g.moveTo(x(1), base - needed * (base - 34));
  g.lineTo(width - MARGIN, base - needed * (base - 34));
  if (needed <= 1) g.stroke();
  g.setLineDash([]);
  // The fault or seam: inclined, and red once it has slipped.
  g.strokeStyle = slipped ? "#d1495b" : ink;
  g.lineWidth = slipped ? 5 : 2;
  g.beginPath();
  g.moveTo(x(1) - 16, base + 2);
  g.lineTo(x(1) + 16, 20);
  g.stroke();
  g.fillStyle = ink;
  g.fillRect(x(0) - 2, 18, 4, base - 18);
  g.fillText(s.names[0], x(0) + 6, 12);
  g.fillText(`${s.names[1]}, ${format(s.distance, "m")} away`, x(1) + 20, 12);
  // How much of its strength the fault is using.
  const gauge = height - 30;
  const span = width - 2 * MARGIN;
  g.fillStyle = slipped ? "#d1495b" : "#3b82c4";
  g.fillRect(MARGIN, gauge, span * Math.min(1, used), 12);
  g.strokeStyle = ink;
  g.lineWidth = 1;
  g.strokeRect(MARGIN, gauge, span, 12);
  g.fillStyle = ink;
  g.fillText(slipped ? "Strength used: all of it. It slips." : `Strength used by the ${s.names[1]}: ${(100 * used).toFixed(0)} %`, MARGIN, gauge - 5);

  readouts(well.querySelector(".numbers"), [
    ["Time since the pressure rose", duration(seconds)],
    ["Pressure added at the source", format(forced * s.stress, "Pa")],
    [`Pressure added at the ${s.names[1]}`, format(forced * s.stress * flow.there[i], "Pa")],
    ["It slips after", first < 0 ? "never, in this run" : duration((flow.times[first] * s.distance ** 2) / s.c)],
  ]);
  at.nextElementSibling.value = duration(seconds);
  close.nextElementSibling.value = `${(100 * ready).toFixed(0)} %`;
  push.nextElementSibling.value = `${(100 * forced).toFixed(0)} % of effective stress`;
  well.dataset.used = used;
  well.dataset.slip = first < 0 ? -1 : (flow.times[first] * s.distance ** 2) / s.c;
}

scenes(well, (name) => {
  site = name;
  updateWell();
});
for (const i of [at, close, push]) i.oninput = updateWell;
player(well, at, updateWell);
redraw(well, updateWell);
