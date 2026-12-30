# Earthquakes people set off

People can set off earthquakes. They do not make the stress: they spend what is already
there, by changing the pressure of the water in the rock or by emptying it.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/pressure.js"></script>

## Oklahoma: pushing water in

<div class="demo map-demo" data-region="oklahoma" data-bounds="-100,33.8,-94.6,37.2" data-since="2016" data-until="2016" data-marks='[[-97.52, 35.47, "Oklahoma City", "below"], [-96.93, 36.43, "2016 Pawnee", "above"]]' aria-label="Oklahoma: earthquakes of magnitude 4 and over">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 4 and over, those of 2016 · <span class="dot past"></span> other years since 1900 · lines: none mapped in this dataset.</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 128" role="img" aria-label="Bar chart of magnitude 3 and larger earthquakes in Oklahoma per year: 1 to 3 before 2009, 100 in 2013, 585 in 2014">
<text x="160" y="23" text-anchor="end" font-weight="bold">1975–2008</text>
<text x="160" y="38" text-anchor="end">a normal year</text>
<rect x="170" y="16" width="3" height="20" rx="3" fill="var(--quake)"/>
<text x="179" y="31" text-anchor="start">1 to 3</text>
<text x="160" y="61" text-anchor="end" font-weight="bold">2013</text>
<text x="160" y="76" text-anchor="end"></text>
<rect x="170" y="54" width="50" height="20" rx="3" fill="var(--water)"/>
<text x="226" y="69" text-anchor="start">100</text>
<text x="160" y="99" text-anchor="end" font-weight="bold">2014</text>
<text x="160" y="114" text-anchor="end"></text>
<rect x="170" y="92" width="290" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="107" text-anchor="start">585</text>
</svg>
<figcaption>Oklahoma's earthquakes of magnitude 3 and over, per year.</figcaption>
</figure>

From 2009, huge volumes of salty wastewater from oil wells were pumped deep underground. Quakes
rose more than two hundredfold, up to a magnitude 5.8 at Pawnee in 2016. Regulators then ordered
dozens of disposal wells closed.

<div class="demo pressure-demo">
<canvas class="curve" role="img" aria-label="Pressure rise against distance"></canvas>
<canvas class="ground" role="img" aria-label="Distance reached against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Pressure rise at the source <input type="range" data-name="source" min="0.5" max="15" step="0.5" value="3"> <output></output></label>
<label>Rise the fault needs <input type="range" data-name="needed" min="0.05" max="3" step="0.05" value="0.1"> <output></output></label>
<label>Years <input type="range" data-name="years" min="1" max="50" step="1" value="5"> <output></output></label>
<label>Ease of flow (log scale) <input type="range" data-name="d" min="-3" max="1" step="0.1" value="-0.3"> <output></output></label>
</p>
</div>

The reach grows as the square root of time, so faults kilometres from a well can slip **years** after
pumping starts, and some pressure goes on spreading after it stops.

```rust,ignore
{{#include ../crates/mech/src/trigger.rs:front}}
```

## Groningen: taking gas out

The Groningen field in the Netherlands produced gas from 1963. Here pressure **fell**, which the
demo above cannot show. The porous rock compacts as it empties, the ground sinks (37 cm by 2018),
and old faults in and beside the reservoir are sheared. The largest shock was magnitude 3.6, in 2012:
small, but shallow, under brick houses, thousands of which needed strengthening. Production was
ended.

[Chapter 5](05-pore-water.md) has the other half of this: water squeezed out of a loaded clay.

## Where this comes from

Wikipedia's articles on the 2016 Oklahoma earthquake and the Groningen gas field (read December
2026); some figures there were read in summary.

## Exercises

1. Pumping stops. Why can the largest earthquake come afterwards?
2. Why does taking fluid out also strain faults?
3. Why can a 3.6 damage houses that a distant 6 would not?
