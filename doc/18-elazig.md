# Elazığ 2020 and the gaps that remain

Through most of the twentieth century the East Anatolian Fault was far quieter than the North
Anatolian, though not silent: Bingöl was struck in 1971. Then, in January
2020, a magnitude 6.7 struck near Sivrice in Elazığ, and in 2023 the great pair followed to the
south-west. What is left?

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-bounds="36.4,36.9,41.4,39.6" data-since="2020" data-until="2020" data-marks='[[39.22, 38.67, "Elazığ", "above"], [39.06, 38.43, "2020", "below"], [38.3, 38.35, "Malatya", "left"], [39.95, 38.73, "Palu", "above"], [40.5, 38.89, "Bingöl", "above"], [37.0, 37.3, "2023", "right"]]' aria-label="The East Anatolian Fault: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, that of 2020 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

## Which stretches were loaded

Run the calculation of [the march west](13-march.md) again, mirrored for a left-lateral fault, with
rough traces of 2020 (1 m of slip) and 2023 (4 m):

<figure class="drawing">
<svg viewBox="0 0 600 166" role="img" aria-label="Bar chart of modelled stress added to four quiet stretches by the 2020 and 2023 earthquakes, all positive">
<text x="190" y="23" text-anchor="end" font-weight="bold">Pütürge</text>
<text x="190" y="38" text-anchor="end">between 2020 and 2023</text>
<rect x="200" y="16" width="260" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">+0.47 MPa</text>
<text x="190" y="61" text-anchor="end" font-weight="bold">Palu</text>
<text x="190" y="76" text-anchor="end">quiet since 1874</text>
<rect x="200" y="54" width="144" height="20" rx="3" fill="var(--quake)"/>
<text x="350" y="69" text-anchor="start">+0.26 MPa</text>
<text x="190" y="99" text-anchor="end" font-weight="bold">Hacıpaşa</text>
<text x="190" y="114" text-anchor="end">south of Antakya</text>
<rect x="200" y="92" width="105" height="20" rx="3" fill="var(--quake)"/>
<text x="311" y="107" text-anchor="start">+0.19 MPa</text>
<text x="190" y="137" text-anchor="end" font-weight="bold">Karlıova end</text>
<text x="190" y="152" text-anchor="end">quiet since 1866</text>
<rect x="200" y="130" width="33" height="20" rx="3" fill="var(--quake)"/>
<text x="239" y="145" text-anchor="start">+0.06 MPa</text>
</svg>
<figcaption>Stress added by 2020 and 2023, in the flat model. Rough figures, and too large for the far ones.</figcaption>
</figure>

All four come out **loaded**. Pütürge, squeezed between the two ruptures, gets the most.

## What each owes

<div class="demo budget-demo" data-stretches='[["Pütürge gap", 30, 8, 1905], ["Palu (since 1874)", 77, 8, 1874], ["Hacıpaşa (since 1408)", 45, 5, 1408], ["Karlıova end (since 1866)", 35, 10, 1866]]'>
<canvas class="plot" role="img" aria-label="Slip owed by the fault, growing with the years"></canvas>
<dl class="numbers"></dl>
<p>
<label>Stretch <select data-name="stretch"></select></label>
<label>Length <input type="range" data-name="length" min="10" max="300" step="5"> <output></output></label>
<label>Slip rate <input type="range" data-name="rate" min="1" max="30" step="0.5"> <output></output></label>
<label>Locked down to <input type="range" data-name="depth" min="5" max="25" step="1" value="15"> <output></output></label>
<label>Share stored <input type="range" data-name="locked" min="0.1" max="1" step="0.05" value="1"> <output></output></label>
</p>
</div>

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

Loading says which stretches were pushed; the budget says how much they had already stored. A
stretch that is high in both deserves attention. Neither gives a date.

**Weak points.** The year the Pütürge gap last broke is not established here: the demo's 1905 is an
assumption. Slip rates along this fault are reported to fall from about 10 mm a year in the
north-east to about 3 in the south-west, and estimates differ. Lengths are rounded. The stress
model is flat, with rupture traces a few tens of kilometres coarse.

## Where this comes from

Wikipedia's articles on the 2020 Elazığ and 2023 Turkey–Syria earthquakes and on the East Anatolian
Fault (read December 2026). The stress figures are this book's own model.

## Exercises

1. Why is a gap between two ruptures loaded from both sides?
2. Palu owes about 1.2 m. What magnitude is that over 77 km by 15 km?
3. Which matters more for hazard: a small stress added to a full fault, or a large one to an empty
   one?
