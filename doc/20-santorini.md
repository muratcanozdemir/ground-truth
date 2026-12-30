# Santorini and Amorgos: magma or fault?

Between Santorini and Amorgos lies some of the most restless sea floor in Europe. In 1956 a
fault there broke in a magnitude 7.7 earthquake with a great wave. In early 2025 the same waters
shook hundreds of times in a few weeks, schools closed and thousands left Santorini. The second
time, it was mostly **magma** moving.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>

<div class="demo map-demo" data-bounds="24.6,35.9,27.0,37.3" data-since="1956" data-until="1956" data-marks='[[25.43, 36.42, "Santorini", "below"], [25.49, 36.53, "Kolumbo", "above"], [25.9, 36.83, "Amorgos", "above"], [25.96, 36.67, "1956", "right"]]' aria-label="Santorini and Amorgos: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, 1956 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 128" role="img" aria-label="Bar chart of magnitudes: 7.7 and 7.2 in 1956, and 5.3 as the largest of 2025">
<text x="180" y="23" text-anchor="end" font-weight="bold">9 July 1956</text>
<text x="180" y="38" text-anchor="end">Amorgos</text>
<rect x="190" y="16" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">Mw 7.7</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">13 minutes later</text>
<text x="180" y="76" text-anchor="end">near Santorini</text>
<rect x="190" y="54" width="252" height="20" rx="3" fill="var(--quake)"/>
<text x="448" y="69" text-anchor="start">Mw 7.2</text>
<text x="180" y="99" text-anchor="end" font-weight="bold">10 February 2025</text>
<text x="180" y="114" text-anchor="end">largest of the swarm</text>
<rect x="190" y="92" width="186" height="20" rx="3" fill="var(--water)"/>
<text x="382" y="107" text-anchor="start">Mw 5.3</text>
</svg>
<figcaption>Bars show magnitude, a logarithmic measure: 7.7 is some four thousand times the moment of 5.3.</figcaption>
</figure>

## 1956: a fault

A normal fault: the sea floor on one side dropped. Studies give a rupture some 110 km long reaching
26 km down, dipping to the south-east, one of them at about 25°. The wave reached 30 m in places;
one study finds that landslides it set off made most of that.

## 2025: a swarm

No single large shock, but a crowd of small and moderate ones, migrating, the largest 5.3. Later
analysis describes a **dike** some 13 km long: a thin vertical sheet of molten rock forcing its way
through the crust, cracking the rock around it as it goes.

## Telling them apart

Both make earthquakes. They move the surface differently, and satellites and GPS can see that.

<div class="demo dip-demo" data-cases='[["A dike: a vertical crack opening", 4, 10, 90, 0, 2, 0, 40], ["A normal fault like 1956", 3, 45, 25, -8, 0, 0, 90]]'>
<canvas class="curve" role="img" aria-label="Movement of the surface above the fault"></canvas>
<canvas class="ground" style="height:220px" role="img" aria-label="A cross-section with the fault to scale"></canvas>
<dl class="numbers"></dl>
<p>
<label>Case <select data-name="case"></select></label>
<label>Depth of the upper edge <input type="range" data-name="top" min="0" max="30" step="0.5"> <output></output></label>
<label>Width down the dip <input type="range" data-name="width" min="2" max="150" step="1"> <output></output></label>
<label>Dip <input type="range" data-name="dip" min="5" max="90" step="1"> <output></output></label>
<label>Slip (thrust + / normal −) <input type="range" data-name="slip" min="-30" max="30" step="0.1"> <output></output></label>
<label>Opening <input type="range" data-name="open" min="0" max="5" step="0.1"> <output></output></label>
<label>Second fault at <input type="range" data-name="gap" min="0" max="60" step="1"> <output></output></label>
</p>
</div>

1. **The dike** pushes the ground apart sideways, raises it on **both** sides, and can leave a
   trough between, over the dike itself, where it barely rises.
2. **The fault** is lopsided: one side down a lot, the other up a little.
3. **Bring the dike up** (smaller depth of upper edge). The two humps move together and the trough
   sharpens.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

The other sign is time. A main shock is followed by smaller ones that die away; a dike brings a
swarm that waxes, wanes and **moves** as the crack advances.

**What is assumed.** The dike's depth (4 km), height (10 km) and opening (2 m), and the fault's
8 m of slip, are choices of this page, not measurements. The model is a cross-section of uniform
rock, with no sea, no volcano and no magma pressure: the opening is prescribed, not computed.

## Where this comes from

Wikipedia's articles on the 1956 Amorgos earthquake, Santorini and Kolumbo (read December 2026).
For the coupled magma system beneath Santorini and Kolumbo see Isken et al., *Nature* 645, 2025.
The dike's length is from its abstract; this page has not read the paper itself.

## Exercises

1. Why would a dike raise the ground on both sides?
2. How would you tell a swarm from a main shock and its aftershocks, using only times and sizes?
3. Why do islands need instruments on the sea floor as well as on land?
