// Chapter 1: a plate on a foundation.
import { MARGIN, array, context, format, readouts, redraw, scaleBar, wasm } from "./common.js";

const NODES = 801;
const G = 9.81;

const scenes = {
  slab: {
    modulus: 30e9,
    poisson: 0.2,
    materials: {
      // Each slider: label, range, start, the unit shown, and the value in SI units.
      pressure: { name: "Pressure under the wall", min: 50, max: 400, step: 10, value: 200, unit: "kPa", si: (v) => v * 1e3 },
      thickness: { name: "Slab thickness", min: 0.2, max: 1.5, step: 0.05, value: 0.5, unit: "m", si: (v) => v },
      foundation: { name: "Sand stiffness k", min: 10, max: 80, step: 1, value: 40, unit: "MN/m³", si: (v) => v * 1e6 },
    },
  },
  ocean: {
    modulus: 70e9,
    poisson: 0.25,
    materials: {
      pressure: { name: "Pressure of the ridge", min: 10, max: 100, step: 5, value: 70, unit: "MPa", si: (v) => v * 1e6 },
      thickness: { name: "Elastic thickness", min: 15, max: 45, step: 1, value: 30, unit: "km", si: (v) => v * 1e3 },
      foundation: { name: "Density of the fill", min: 1030, max: 2800, step: 10, value: 2700, unit: "kg/m³", si: (v) => (3300 - v) * G },
    },
  },
};

const root = document.querySelector(".beam");
const shape = Object.fromEntries([...root.querySelectorAll("input[data-shape]")].map((i) => [i.dataset.shape, i]));
const material = Object.fromEntries([...root.querySelectorAll("input[data-material]")].map((i) => [i.dataset.material, i]));
const [section, momentPlot, shearPlot] = ["section", "moment", "shear"].map((c) => root.querySelector(`canvas.${c}`));
let scene = "slab";

function solve() {
  const { modulus, poisson, materials } = scenes[scene];
  const [pressure, thickness, foundation] = ["pressure", "thickness", "foundation"].map((name) =>
    materials[name].si(Number(material[name].value)),
  );
  const length = Number(shape.length.value);
  const half = Math.min(Number(shape.half.value), length / 2);
  // The position slider runs from one edge to the other, keeping the whole load on the plate.
  const centre = half + Number(shape.centre.value) * (length - 2 * half);
  const at = wasm.beam(modulus, poisson, thickness, foundation, pressure, length, centre, half);
  const out = array(at, 2 + 3 * NODES);
  const part = (n) => out.subarray(2 + n * NODES, 2 + (n + 1) * NODES);
  return {
    pressure, thickness, foundation, length, half, centre,
    rigidity: out[0],
    alpha: out[1],
    deflection: part(0),
    moment: part(1),
    shear: part(2),
  };
}

const xAt = (node, width) => MARGIN + (node / (NODES - 1)) * (width - 2 * MARGIN);

function path(g, values, width, y) {
  values.forEach((v, i) => (i ? g.lineTo(xAt(i, width), y(v)) : g.moveTo(xAt(i, width), y(v))));
}

function drawSection(s) {
  const { g, width, height, ink } = context(section);
  const level = height * 0.42;
  const metres = s.length * s.alpha;
  const perMetre = (width - 2 * MARGIN) / metres;
  // Sag is drawn many times life size: 45 pixels for q/k at the starting values, less if it
  // would not fit.
  const start = scenes[scene].materials;
  const usual = start.pressure.si(start.pressure.value) / start.foundation.si(start.foundation.value);
  const deepest = Math.max(...s.deflection.map(Math.abs));
  const gain = Math.min(45 / usual, (height * 0.34) / deepest);
  const y = (w) => level + w * gain;

  // What holds the plate up: sand, or mantle.
  g.beginPath();
  path(g, s.deflection, width, y);
  g.lineTo(width - MARGIN, height);
  g.lineTo(MARGIN, height);
  g.closePath();
  g.fillStyle = scene === "slab" ? "#c9a45c66" : "#d5622b66";
  g.fill();
  // The sea above the ocean plate.
  if (scene === "ocean") {
    g.beginPath();
    path(g, s.deflection, width, y);
    g.lineTo(width - MARGIN, 16);
    g.lineTo(MARGIN, 16);
    g.closePath();
    g.fillStyle = "#3b82c433";
    g.fill();
  }
  // The load, resting on the plate.
  const first = Math.round(((s.centre - s.half) / s.length) * (NODES - 1));
  const last = Math.round(((s.centre + s.half) / s.length) * (NODES - 1));
  const tall = 15 + 40 * (Number(material.pressure.value) / Number(material.pressure.max));
  g.beginPath();
  for (let i = first; i <= last; i++) g.lineTo(xAt(i, width), y(s.deflection[i]) - 6);
  g.lineTo(xAt(last, width), y(s.deflection[last]) - 6 - tall);
  g.lineTo(xAt(first, width), y(s.deflection[first]) - 6 - tall);
  g.closePath();
  g.fillStyle = "#808080";
  g.fill();
  // Where the plate was, and where it is now.
  g.strokeStyle = ink;
  g.globalAlpha = 0.5;
  g.setLineDash([4, 4]);
  g.beginPath();
  g.moveTo(MARGIN, level);
  g.lineTo(width - MARGIN, level);
  g.stroke();
  g.setLineDash([]);
  g.globalAlpha = 1;
  g.lineWidth = 8;
  g.beginPath();
  path(g, s.deflection, width, y);
  g.stroke();

  scaleBar({ g, height, ink }, metres, perMetre);
  const times = Number((gain / perMetre).toPrecision(2));
  g.textAlign = "right";
  g.fillText(`Vertical exaggeration of the sag: ×${times.toLocaleString("en")}`, width - MARGIN, 12);
}

/** A diagram along the plate, positive downward as engineers draw bending moments. */
function drawDiagram(canvas, values, title, unit, colour) {
  const { g, width, height, ink } = context(canvas);
  const most = Math.max(...values.map(Math.abs));
  const middle = height / 2 + 6;
  const y = (v) => middle + (v / (most || 1)) * (height / 2 - 12);
  g.beginPath();
  g.moveTo(MARGIN, middle);
  path(g, values, width, y);
  g.lineTo(width - MARGIN, middle);
  g.fillStyle = `${colour}55`;
  g.fill();
  g.strokeStyle = colour;
  g.lineWidth = 2;
  g.beginPath();
  path(g, values, width, y);
  g.stroke();
  g.strokeStyle = ink;
  g.globalAlpha = 0.4;
  g.lineWidth = 1;
  g.beginPath();
  g.moveTo(MARGIN, middle);
  g.lineTo(width - MARGIN, middle);
  g.stroke();
  g.globalAlpha = 1;
  g.fillStyle = ink;
  g.fillText(`${title}, largest ${format(most, unit)}`, MARGIN, 12);
}

function update() {
  const s = solve();
  const largest = (values) => Math.max(...values.map(Math.abs));
  const sag = Math.max(...s.deflection);
  const rise = Math.max(0, -Math.min(...s.deflection));
  const stress = (6 * largest(s.moment)) / s.thickness ** 2;
  const numbers = [
    ["Flexural length α", format(s.alpha, "m")],
    ["Flexural rigidity D", format(s.rigidity, "N·m")],
    ["Largest sag", format(sag, "m")],
    ["Largest rise", format(rise, "m")],
    [scene === "slab" ? "Largest bearing pressure" : "Largest buoyant push", format(s.foundation * sag, "Pa")],
    ["Largest bending stress", format(stress, "Pa")],
  ];
  readouts(root.querySelector(".numbers"), numbers);
  shape.length.nextElementSibling.value = `${Number(s.length.toFixed(1))} α = ${format(s.length * s.alpha, "m")}`;
  shape.centre.nextElementSibling.value = `${format(s.centre * s.alpha, "m")} from the left`;
  shape.half.nextElementSibling.value = `${Number(s.half.toFixed(2))} α = ${format(s.half * s.alpha, "m")}`;
  for (const [name, input] of Object.entries(material))
    input.nextElementSibling.value = `${input.value} ${scenes[scene].materials[name].unit}`;
  drawSection(s);
  drawDiagram(momentPlot, s.moment, "Bending moment M", "N·m/m", "#d1495b");
  drawDiagram(shearPlot, s.shear, "Shear force V", "N/m", "#2a9d8f");
  root.dataset.alpha = s.alpha;
  root.dataset.sag = sag / (s.pressure / s.foundation);
}

/** Puts a scene's materials on the sliders, remembering what the other one was left at. */
function show(name) {
  for (const [key, input] of Object.entries(material)) {
    if (input.dataset.shown) scenes[scene].materials[key].now = input.value;
  }
  scene = name;
  for (const [key, input] of Object.entries(material)) {
    const { name: label, min, max, step, value, now } = scenes[scene].materials[key];
    Object.assign(input, { min, max, step });
    input.value = now ?? value;
    input.dataset.shown = "true";
    input.previousElementSibling.textContent = label;
  }
  for (const button of root.querySelectorAll("button[data-scene]"))
    button.setAttribute("aria-pressed", button.dataset.scene === scene);
  update();
}

function drag(event) {
  const { left, width } = section.getBoundingClientRect();
  const length = Number(shape.length.value);
  const half = Math.min(Number(shape.half.value), length / 2);
  const x = ((event.clientX - left - MARGIN) / (width - 2 * MARGIN)) * length;
  shape.centre.value = length > 2 * half ? (x - half) / (length - 2 * half) : 0.5;
  update();
}

for (const button of root.querySelectorAll("button[data-scene]")) button.onclick = () => show(button.dataset.scene);
for (const input of root.querySelectorAll("input[type=range]")) input.oninput = update;
root.querySelector("button.edge").onclick = () => {
  shape.centre.value = 0;
  update();
};
section.onpointerdown = (event) => {
  section.setPointerCapture(event.pointerId);
  drag(event);
};
section.onpointermove = (event) => {
  if (section.hasPointerCapture(event.pointerId)) drag(event);
};
show("slab");
redraw(root, update);
