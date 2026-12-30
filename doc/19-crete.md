# Crete, 365 and 1303: which fault lifted an island?

On the morning of 21 July 365 the western end of Crete rose out of the sea, by as much as 9 m.
You can still walk on the old shoreline, a band of dead sea life stranded on the cliffs. The wave
that followed drove ships ashore at Alexandria. In 1303 it happened again, further east.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>

<div class="demo map-demo" data-bounds="21.0,33.4,30.0,37.6" data-since="1900" data-until="2100" data-marks='[[24.0, 35.5, "Chania", "above"], [25.1, 35.3, "Heraklion", "above"], [23.5, 35.3, "raised coast", "left"], [28.2, 36.4, "Rhodes", "above"]]' aria-label="The Hellenic arc around Crete: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, all since 1900 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="The two great earthquakes of the Hellenic arc: 365 and 1303">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M106 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="106" cy="120" r="19" fill="var(--quake)" fill-opacity="0.75"/>
<text x="106" y="74" text-anchor="middle" font-weight="bold">365</text>
<text x="106" y="88" text-anchor="middle">west of Crete · 8.5</text>
<path d="M481 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="481" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="481" y="148" text-anchor="middle" font-weight="bold">1303</text>
<text x="481" y="162" text-anchor="middle">Crete–Rhodes · 8.0</text>
</svg>
<figcaption>The two great ones. Both magnitudes are estimates made from their effects.</figcaption>
</figure>

<figure class="drawing">
<svg viewBox="0 0 600 90" role="img" aria-label="Bar chart: nine metres of run-up at Alexandria in 1303, and nine metres of uplift on Crete in 365">
<text x="180" y="23" text-anchor="end" font-weight="bold">Alexandria, 1303</text>
<text x="180" y="38" text-anchor="end">modelled run-up</text>
<rect x="190" y="16" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">about 9 m</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">Crete's shore, 365</text>
<text x="180" y="76" text-anchor="end">land raised</text>
<rect x="190" y="54" width="270" height="20" rx="3" fill="var(--calm)"/>
<text x="466" y="69" text-anchor="start">about 9 m</text>
</svg>
<figcaption>Two different nine metres: water in Egypt, and rock on Crete.</figcaption>
</figure>

## Which fault?

South of Crete, the floor of the Mediterranean (part of Africa) goes down under the Aegean. It is
natural to blame the great contact surface between them. But a fault can only lift the ground that
is **above** it, and how much depends on its depth and dip. Three candidates, each cut from south (left) to
north (right):

<div class="demo dip-demo" data-cases='[["A steeper splay thrust, reaching near the surface", 2, 60, 35, 20, 0, 0, 120], ["The contact surface between the plates", 15, 120, 12, 20, 0, 0, 160], ["A normal fault under western Crete", 1, 30, 60, -12, 0, 0, 80]]'>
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

1. **The splay.** Large, concentrated uplift close behind the trace: metres, over a few tens of
   kilometres.
2. **The plate contact.** The same slip, deeper and flatter, spreads a smaller rise over a wider
   strip.
3. **A normal fault.** It can also raise its footwall, but by less than it drops the other side.

To raise the coast by 9 m takes slip of **many metres** on any of them, which is why the magnitude
comes out above 8. The sizes, dips and 20 m of slip here are assumptions chosen to be of the right
order; they are not measurements.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

The formula is checked against an independent construction: the field of a dislocation in
unbounded rock, corrected so that the surface carries no force.

## Unsettled

Which fault moved in 365 is **disputed**: a splay thrust, the plate contact, or known normal faults
have all been proposed, and some historians ask whether the ancient writers ran several shocks
together. This model is a cross-section, so it cannot use the shape of the uplifted coast along the
island, which is one of the arguments.

## Where this comes from

Wikipedia's articles on the 365 and 1303 Crete earthquakes and the Hellenic Trench (read December
2026), which cite Stiros (2001, 2010), Ott et al. (2021) and others.

## Exercises

1. Why does a fault lift only what is above it?
2. Make the splay deeper. What happens to the width of the raised strip, and to its height?
3. If 9 m is lifted once in 5,000 years, what is the average rise per year, and why would nobody
   notice it that way?
