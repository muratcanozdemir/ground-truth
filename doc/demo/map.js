// Fault lines: a map of faults and earthquakes. The data is cut by scripts/maps.py; see
// doc/map/LICENSE.md. A `.map-demo` element says what to show:
//   data-bounds="west,south,east,north"
//   data-since, data-until: earthquakes of these years are picked out
//   data-marks='[[lon, lat, "label", "side"]]': places, side being where the label goes
const SVG = "http://www.w3.org/2000/svg";
const version = new URL(import.meta.url).search;
const load = async (name) => (await fetch(new URL(`../map/${name}.json${version}`, import.meta.url))).json();
// Turkey and the Aegean, or the region a map names in data-region.
const sets = new Map();
for (const { dataset } of document.querySelectorAll(".map-demo")) {
  const prefix = dataset.region ? `${dataset.region}-` : "";
  if (!sets.has(prefix)) sets.set(prefix, await Promise.all(["land", "faults", "quakes"].map((n) => load(prefix + n))));
}

function node(parent, name, attributes, text) {
  const e = document.createElementNS(SVG, name);
  for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
  if (text !== undefined) e.textContent = text;
  parent.append(e);
  return e;
}

function draw(root) {
  const [west, south, east, north] = root.dataset.bounds.split(",").map(Number);
  const since = Number(root.dataset.since ?? 1900);
  const until = Number(root.dataset.until ?? 2100);
  const marks = JSON.parse(root.dataset.marks ?? "[]");
  const [land, faults, quakes] = sets.get(root.dataset.region ? `${root.dataset.region}-` : "");
  const width = Math.max(280, root.querySelector(".map").clientWidth);
  // A degree of longitude is shorter than one of latitude by the cosine of the latitude.
  const east_ = Math.cos((((south + north) / 2) * Math.PI) / 180);
  const unit = width / ((east - west) * east_);
  const height = Math.round((north - south) * unit);
  const x = (lon) => (lon - west) * east_ * unit;
  const y = (lat) => (north - lat) * unit;
  const path = (line) => line.map(([a, b], i) => `${i ? "L" : "M"}${x(a).toFixed(1)} ${y(b).toFixed(1)}`).join("");
  const near = ([a, b]) => a >= west && a <= east && b >= south && b <= north;

  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
  svg.setAttribute("width", "100%");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", root.getAttribute("aria-label"));
  node(svg, "rect", { class: "sea", width, height });
  node(svg, "path", { class: "land", d: land.map((ring) => path(ring) + "Z").join(""), "fill-rule": "evenodd" });

  const said = root.querySelector(".said");
  const resting = said.textContent;
  const tell = (e, text) => {
    for (const event of ["pointerenter", "focus", "click"]) e.addEventListener(event, () => (said.textContent = text));
    e.addEventListener("pointerleave", () => (said.textContent = resting));
    node(e, "title", {}, text);
  };

  for (const [name, kind, line] of faults) {
    if (!line.some(near)) continue;
    node(svg, "path", { class: "fault", d: path(line) });
    // A wider, unseen line to point at.
    if (name || kind) tell(node(svg, "path", { class: "hit", d: path(line) }), [name || "Unnamed fault", kind.replaceAll("_", " ").toLowerCase()].filter(Boolean).join(", "));
  }

  // Large ones first, so that small ones stay on top and can be pointed at.
  const shown = quakes.filter((q) => near([q[2], q[3]])).sort((a, b) => b[1] - a[1]);
  const radius = (m) => Math.max(2.5, 3 * 1.9 ** (m - 6)) * Math.min(1, Math.max(0.6, width / 700));
  let picked = 0;
  for (const [date, magnitude, lon, lat] of shown) {
    const year = Number(date.slice(0, 4));
    const on = year >= since && year <= until;
    picked += on;
    const dot = node(svg, "circle", { class: on ? "quake on" : "quake", cx: x(lon), cy: y(lat), r: radius(magnitude) });
    if (on) dot.setAttribute("tabindex", "0");
    tell(dot, `${date}, magnitude ${magnitude}`);
  }

  for (const [lon, lat, label, side = "right"] of marks) {
    node(svg, "circle", { class: "mark", cx: x(lon), cy: y(lat), r: 4 });
    const place = { right: [8, 4, "start"], left: [-8, 4, "end"], above: [0, -9, "middle"], below: [0, 16, "middle"] }[side];
    node(svg, "text", { x: x(lon) + place[0], y: y(lat) + place[1], "text-anchor": place[2] }, label);
  }

  // A scale bar: a round length, at most a quarter of the width.
  const span = (east - west) * east_ * 111;
  const km = [200, 100, 50, 20, 10].find((n) => n <= span / 4) ?? 5;
  const bar = (km / 111) * unit;
  node(svg, "path", { class: "scale", d: `M10 ${height - 12}h${bar}m0 -4v8m${-bar} -8v8` });
  node(svg, "text", { x: 10, y: height - 20 }, `${km} km`);

  root.querySelector(".map").replaceChildren(svg);
  root.dataset.quakes = picked;
  root.dataset.ready = "true";
}

for (const root of document.querySelectorAll(".map-demo")) {
  let last = 0;
  draw(root);
  new ResizeObserver(() => {
    const width = root.querySelector(".map").clientWidth;
    if (width !== last) draw(root);
    last = width;
  }).observe(root);
}
