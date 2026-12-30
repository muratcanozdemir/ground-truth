# 6 February 2023: two great earthquakes

On 6 February 2023 a magnitude 7.8 earthquake tore along the East Anatolian Fault, and nine hours
later a magnitude 7.7 broke a second fault to the north. More than 53,000 people died in Turkey and
several thousand in Syria. Antakya, [a chapter of its own](11-antakya.md), was among the worst hit.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dynamic.js"></script>

<div class="demo map-demo" data-bounds="35.4,35.7,39.6,39.1" data-since="2023" data-until="2023" data-marks='[[36.16, 36.2, "Antakya", "left"], [37.03, 37.17, "first shock", "right"], [37.24, 38.09, "second, 9 h later", "above"], [37.38, 37.06, "Gaziantep", "below"], [38.3, 38.35, "Malatya", "above"]]' aria-label="South-east Turkey: active faults and the 2023 earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, those of 2023 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 90" role="img" aria-label="Bar chart of the two rupture lengths, about 320 km and about 100 to 150 km">
<text x="180" y="23" text-anchor="end" font-weight="bold">Magnitude 7.8</text>
<text x="180" y="38" text-anchor="end">04:17 local, Pazarcık</text>
<rect x="190" y="16" width="330" height="20" rx="3" fill="var(--quake)"/>
<text x="526" y="31" text-anchor="start">about 320 km</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">Magnitude 7.7</text>
<text x="180" y="76" text-anchor="end">13:24 local, Elbistan</text>
<rect x="190" y="54" width="155" height="20" rx="3" fill="var(--water)"/>
<text x="351" y="69" text-anchor="start">about 100–150 km</text>
</svg>
<figcaption>Two great earthquakes on one day. Reported lengths differ between studies.</figcaption>
</figure>

## How the first one ran

<figure class="drawing">
<svg viewBox="0 0 600 220" role="img" aria-label="Sketch: the first rupture started on a side fault, joined the main fault, and then ran both ways">
<path d="M60 170L250 120L420 80L540 62" stroke="var(--quake)" stroke-width="7" fill="none" stroke-linecap="round"/>
<path d="M300 170L250 120" stroke="var(--water)" stroke-width="7" fill="none" stroke-linecap="round"/>
<circle cx="300" cy="170" r="9" fill="var(--fg)"/>
<text x="312" y="190" text-anchor="start" font-weight="bold">1. starts on a side fault</text>
<text x="262" y="112" text-anchor="end" font-weight="bold">2. reaches the main fault</text>
<text x="470" y="100" text-anchor="middle" font-weight="bold">3. runs north-east</text>
<text x="120" y="185" text-anchor="middle" font-weight="bold">3. and south-west</text>
<text x="60" y="210" text-anchor="middle">toward Antakya</text>
<text x="550" y="50" text-anchor="end">toward Malatya</text>
</svg>
<figcaption>The first shock, as published reconstructions describe it. A sketch, not to scale.</figcaption>
</figure>

It did not break one tidy plane. It began on a splay, turned onto the main fault, and then ran both
north-east and south-west, through several segments that had been mapped as separate.

## Faster than its own shear waves

Several studies report that parts of these ruptures outran the shear waves of the rock, about 3.4
km/s. That is **supershear**, and no earlier chapter could show it: it needs inertia.

Whether a rupture can do it depends mostly on how close the fault already is to failing:

$$S = \frac{\text{strength} - \text{stress}}{\text{stress} - \text{sliding friction}}$$

In two dimensions, theory (Burridge, 1973; Andrews, 1976) says a rupture can become supershear only
if $S$ is below about 1.77.

<div class="demo dynamic-demo">
<canvas class="plot" style="height:360px" role="img" aria-label="Where and when the fault is slipping, with the fronts of the shear and pressure waves"></canvas>
<dl class="numbers"></dl>
<p>
<label>Strength excess ratio S <input type="range" data-name="excess" min="0.4" max="3" step="0.1" value="0.8"> <output></output></label>
</p>
</div>

1. **S = 0.8.** The orange front runs ahead of the blue shear-wave line, toward the pressure wave.
2. **S = 2.5.** It stays behind the shear wave.
3. **Around S = 1.5** it may still be slower within this picture: the closer to 1.77, the farther a
   rupture must travel before it jumps ahead.

The fault is held still until the stress on it exceeds its strength, which falls as it slips:

```rust,ignore
{{#include ../crates/mech/src/dynamic.rs:fault}}
```

The solver is checked against the divide itself: weak faults must end up above the shear speed,
strong ones below it.

## Why the second one?

The obvious idea is that the first shock loaded the second fault. With the flat model of
[the march west](13-march.md), mirrored for left-lateral faults and fed a rough trace of the first
rupture with 4 m of slip, the change along the second fault comes out **slightly negative, about
−0.1 to −0.2 MPa**.

So this simple model does **not** explain the second earthquake. It has no depth, no bends in the
second fault finer than tens of kilometres, one slip value, and no shaking. The last may matter:
passing waves load a fault briefly and much more strongly than the permanent change. The second
fault also had to be close to failure on its own.

**What the rupture demo cannot do.** Its fault is straight and uniform, so it cannot branch, jump or
slow at a bend. It is two-dimensional, and its stress drop (4 MPa) and weakening distance (0.5 m)
are round numbers, not fitted to 2023.

## Where this comes from

Wikipedia's articles on the 2023 Turkey–Syria earthquakes and the East Anatolian Fault (read
December 2026). Rupture lengths, rupture order and supershear speeds there are summarised from
studies that do not all agree.

## Exercises

1. A front covers 4 km in 0.9 s. Is it supershear?
2. Raising the stress on a fault does what to S?
3. Why can a passing wave set off a fault that the permanent stress change did not load?
