// Fault lines: the creeping section at İsmetpaşa, as a column of patches.
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

// Offset of the wall at the station, built in 1957: year and metres (Bilham et al. 2016, table 1).
const WALL = [[1957, 0], [1969.4, 0.125], [1970.7, 0.161], [1978.7, 0.204], [1980.4, 0.234],
  [1984.4, 0.276], [2007.7, 0.455], [2014.4, 0.509], [2016.3, 0.516]];
const QUAKE = 1944.1;
const SPACING = 0.2; // km, as in mech::fault::creeping

const root = document.querySelector(".creeping-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [wall, depth] = ["wall", "depth"].map((c) => root.querySelector(`canvas.${c}`));
let cycle;

function solve() {
  const address = wasm.creeping_cycle(1000 * Number(knob.depth.value), Number(knob.excess.value));
  const [interval, patches, samples] = array(address, 3);
  const all = array(address, 3 + 2 * patches + 2 * samples).slice(3);
  cycle = {
    interval,
    sudden: all.slice(0, patches),
    quiet: all.slice(patches, 2 * patches),
    surface: Array.from({ length: samples }, (_, i) => [all[2 * patches + 2 * i], all[2 * patches + 2 * i + 1]]),
  };
}

/** Surface slip `years` after the earthquake began. */
function at(years) {
  const s = cycle.surface;
  const i = s.findIndex((p) => p[0] >= years);
  if (i <= 0) return i === 0 ? s[0][1] : NaN;
  const [[t0, a], [t1, b]] = [s[i - 1], s[i]];
  return a + ((years - t0) / (t1 - t0)) * (b - a);
}

/** The model's slip since the wall was built, against the wall's. */
function drawWall() {
  const { g, width, height, ink } = context(wall);
  const first = 1957;
  const last = 2030;
  const built = at(first - QUAKE);
  const years = Array.from({ length: 300 }, (_, i) => first + ((last - first) * i) / 299);
  const model = years.map((y) => at(y - QUAKE) - built);
  const top = Math.max(0.6, ...model.filter(Number.isFinite));
  const x = (y) => MARGIN + ((y - first) / (last - first)) * (width - 2 * MARGIN);
  const y = (v) => height - 20 - (v / top) * (height - 40);
  g.strokeStyle = "#d5622b";
  g.lineWidth = 2;
  g.beginPath();
  model.forEach((v, i) => Number.isFinite(v) && g.lineTo(x(years[i]), y(v)));
  g.stroke();
  for (const [year, offset] of WALL) {
    g.beginPath();
    g.arc(x(year), y(offset), 3.5, 0, 2 * Math.PI);
    g.fill();
  }
  g.fillText(`Slip at the surface since 1957, up to ${top.toFixed(2)} m. Line: model. Dots: the wall.`, MARGIN, 12);
  g.fillStyle = ink;
  for (const year of [1960, 1980, 2000, 2020]) g.fillText(String(year), x(year) - 13, height - 5);
}

/** Who slipped when, down the fault. */
function drawDepth() {
  const { g, width, height, ink } = context(depth);
  const n = cycle.sudden.length;
  const top = Math.max(1, ...cycle.sudden, ...cycle.quiet);
  const x = (v) => MARGIN + 34 + (Math.max(v, 0) / top) * (width - 2 * MARGIN - 34);
  const y = (i) => 22 + ((i + 0.5) / n) * (height - 30);
  for (const [values, colour] of [[cycle.sudden, "#d1495b"], [cycle.quiet, "#3b82c4"]]) {
    g.strokeStyle = colour;
    g.lineWidth = 2;
    g.beginPath();
    values.forEach((v, i) => g.lineTo(x(v), y(i)));
    g.stroke();
  }
  g.fillStyle = ink;
  for (let km = 0; km <= n * SPACING; km += 6) g.fillText(`${km} km`, MARGIN, y(km / SPACING - 0.5) + 4);
  g.fillStyle = "#d1495b";
  g.fillText("slip in the earthquake", MARGIN, 12);
  g.fillStyle = "#3b82c4";
  g.fillText("slip in the years after", MARGIN + 140, 12);
  g.fillStyle = ink;
  g.textAlign = "right";
  g.fillText(`${top.toFixed(1)} m`, width - MARGIN, 12);
}

function draw() {
  if (!cycle.sudden.length) return;
  drawWall();
  drawDepth();
}

function update() {
  solve();
  const some = cycle.sudden.length > 0;
  // Creep over the last ten years of the wall's record.
  const rate = ((at(2016.3 - QUAKE) - at(2006.3 - QUAKE)) / 10) * 1000;
  readouts(root.querySelector(".numbers"), some ? [
    ["Years to the next earthquake", cycle.interval ? cycle.interval.toFixed(0) : "–"],
    ["Surface slip in the earthquake", `${cycle.sudden[0].toFixed(2)} m`],
    ["Largest slip at depth", `${Math.max(...cycle.sudden).toFixed(2)} m`],
    ["Creep, 2006 to 2016", Number.isFinite(rate) ? `${rate.toFixed(1)} mm a year` : "–"],
  ] : [["Earthquakes", "too few to show"]]);
  root.dataset.interval = cycle.interval;
  root.dataset.surface = some ? cycle.sudden[0] : -1;
  root.dataset.rate = Number.isFinite(rate) ? rate : -1;
  draw();
}

function labels() {
  knob.depth.nextElementSibling.value = `${Number(knob.depth.value).toFixed(1)} km`;
  const excess = Number(knob.excess.value);
  knob.excess.nextElementSibling.value = `${excess > 0 ? "+" : ""}${excess.toFixed(3)}`;
}

// Solving takes a moment, so it waits for the slider to be let go.
for (const i of Object.values(knob)) {
  i.oninput = labels;
  i.onchange = update;
}
labels();
solve();
redraw(root, update);
