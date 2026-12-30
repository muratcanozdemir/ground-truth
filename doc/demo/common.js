// What every demo shares. The solving is done in Rust (crates/mech).

// The address carries the version that the build stamps on this script.
const url = new URL("ground_truth.wasm", import.meta.url);
url.search = new URL(import.meta.url).search;
export const wasm = (await WebAssembly.instantiate(await (await fetch(url)).arrayBuffer())).instance.exports;

/** The numbers a solver left at `address`. Read them before the next call. */
export const array = (address, length) => new Float64Array(wasm.memory.buffer, address, length);

/** Three figures, with a prefix on the unit: 2.39 m, 103 km. */
export function format(value, unit) {
  if (value === 0) return `0 ${unit}`;
  // Past tera, prefixes stop being familiar.
  if (Math.abs(value) >= 1e15) {
    const [digits, power] = value.toExponential(2).split("e+");
    return `${digits} × 10${[...power].map((d) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[d]).join("")} ${unit}`;
  }
  const prefixes = { "-3": "m", 0: "", 3: "k", 6: "M", 9: "G", 12: "T" };
  // Nobody says millihertz about ground.
  const power = Math.max(unit === "Hz" ? 0 : -3, Math.min(12, 3 * Math.floor(Math.log10(Math.abs(value)) / 3)));
  return `${Number((value / 10 ** power).toPrecision(3))} ${prefixes[power]}${unit}`;
}

/** A canvas sized to its box at the screen's resolution, and the theme's text colour. */
export function context(canvas) {
  const { width, height } = canvas.getBoundingClientRect();
  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  const g = canvas.getContext("2d");
  g.scale(ratio, ratio);
  const ink = getComputedStyle(canvas).color;
  g.fillStyle = g.strokeStyle = ink;
  g.font = "12px sans-serif";
  return { g, width, height, ink };
}

export const MARGIN = 12;
const xAt = (node, width) => MARGIN + (node / (NODES - 1)) * (width - 2 * MARGIN);

function path(g, values, width, y) {
  values.forEach((v, i) => (i ? g.lineTo(xAt(i, width), y(v)) : g.moveTo(xAt(i, width), y(v))));
}

/** A round length, at most a quarter of `span`, drawn at the bottom left with its name. */
export function scaleBar({ g, height, ink }, span, pixelsPerUnit, unit = "m") {
  const target = span / 4;
  const ten = 10 ** Math.floor(Math.log10(target));
  const bar = [5, 2, 1].map((n) => n * ten).find((n) => n <= target);
  g.strokeStyle = g.fillStyle = ink;
  g.lineWidth = 2;
  g.beginPath();
  for (const [x, dy] of [[0, -4], [0, 4], [0, 0], [bar, 0], [bar, -4], [bar, 4]])
    g[dy === -4 ? "moveTo" : "lineTo"](MARGIN + x * pixelsPerUnit, height - 14 + dy);
  g.stroke();
  g.fillText(format(bar, unit), MARGIN, height - 22);
}

/** Fills a `<dl class="numbers">` with [name, value] pairs. */
export function readouts(list, pairs) {
  list.replaceChildren(
    ...pairs.map(([name, value]) => {
      const box = document.createElement("div");
      box.append(Object.assign(document.createElement("dt"), { textContent: name }));
      box.append(Object.assign(document.createElement("dd"), { textContent: value }));
      return box;
    }),
  );
}

/** Draws now, and again whenever the size or the colour of the page changes. */
export function redraw(root, draw) {
  new ResizeObserver(draw).observe(root);
  new MutationObserver(draw).observe(document.documentElement, { attributeFilter: ["class"] });
  draw();
  root.dataset.ready = "true";
}
