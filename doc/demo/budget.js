// Fault lines: the slip a quiet stretch of fault owes (crates/mech/src/budget.rs). Each
// `.budget-demo` says which stretches to choose from:
//   data-stretches='[["name", length km, rate mm/yr, year it last broke], …]'
import { array, context, readouts, redraw, wasm } from "./common.js";

const NOW = 2026;
// Years before 1 are written as BC.
const when = (year) => (year > 0 ? String(year) : `${1 - year} BC`);

for (const root of document.querySelectorAll(".budget-demo")) {
  const stretches = JSON.parse(root.dataset.stretches);
  const knob = Object.fromEntries([...root.querySelectorAll("[data-name]")].map((i) => [i.dataset.name, i]));
  const chart = root.querySelector("canvas");
  for (const [name] of stretches) knob.stretch.add(new Option(name));
  let owed;

  const load = () => {
    const [, length, rate] = stretches[knob.stretch.selectedIndex];
    knob.length.value = length;
    knob.rate.value = rate;
  };

  function draw() {
    const { g, width, height, ink } = context(chart);
    const since = stretches[knob.stretch.selectedIndex][3];
    const [length, rate, locked] = ["length", "rate", "locked"].map((k) => Number(knob[k].value));
    const end = NOW + 100;
    const most = (rate * locked * (end - since)) / 1000;
    const x = (year) => 40 + ((year - since) / (end - since)) * (width - 52);
    const y = (slip) => height - 22 - (slip / Math.max(most, 0.1)) * (height - 44);
    g.strokeStyle = ink;
    g.lineWidth = 1;
    g.beginPath();
    g.moveTo(40, y(most));
    g.lineTo(40, y(0));
    g.lineTo(width - 12, y(0));
    g.stroke();
    g.fillStyle = "rgba(244, 114, 48, 0.35)";
    g.beginPath();
    g.moveTo(x(since), y(0));
    g.lineTo(x(NOW), y(owed[0]));
    g.lineTo(x(NOW), y(0));
    g.fill();
    g.strokeStyle = "#f47230";
    g.lineWidth = 2;
    g.beginPath();
    g.moveTo(x(since), y(0));
    g.lineTo(x(NOW), y(owed[0]));
    g.stroke();
    g.setLineDash([4, 4]);
    g.beginPath();
    g.moveTo(x(NOW), y(owed[0]));
    g.lineTo(x(end), y(most));
    g.stroke();
    g.setLineDash([]);
    g.fillStyle = ink;
    g.fillText(`Slip owed on ${length} km, m`, 44, 12);
    g.textAlign = "right";
    g.fillText(most.toFixed(1), 36, y(most) + 4);
    g.fillText("0", 36, y(0) + 4);
    if (x(end) - x(NOW) > 60) g.fillText(String(end), width - 12, height - 6);
    g.textAlign = "center";
    g.fillText(String(NOW), x(NOW), height - 6);
    g.textAlign = "left";
    g.fillText(when(since), 40, height - 6);
  }

  function update() {
    const [length, depth, rate, locked] = ["length", "depth", "rate", "locked"].map((k) => Number(knob[k].value));
    const since = stretches[knob.stretch.selectedIndex][3];
    owed = array(wasm.owed(length, depth, rate, NOW - since, locked), 3);
    readouts(root.querySelector(".numbers"), [
      ["Last broke", `${when(since)}, ${NOW - since} years ago`],
      ["Slip owed", `${owed[0].toFixed(1)} m`],
      ["If paid at once", `Mw ${owed[2].toFixed(1)}`],
    ]);
    knob.length.nextElementSibling.value = `${length} km`;
    knob.depth.nextElementSibling.value = `${depth} km`;
    knob.rate.nextElementSibling.value = `${rate} mm/yr`;
    knob.locked.nextElementSibling.value = `${Math.round(100 * locked)}%`;
    root.dataset.slip = owed[0];
    root.dataset.magnitude = owed[2];
    draw();
  }

  knob.stretch.onchange = () => {
    load();
    update();
  };
  for (const [k, i] of Object.entries(knob)) if (k !== "stretch") i.oninput = update;
  load();
  redraw(root, update);
}
