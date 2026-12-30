# The Dead Sea and Cyprus junction

Antakya sits where three boundaries come together: the East Anatolian Fault from the north-east,
the Dead Sea Fault from the south, and the Cyprus arc from the west. The instruments are about a
century old. The written record is two thousand years long.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-bounds="32.6,32.8,38.6,37.4" data-since="2023" data-until="2023" data-marks='[[36.16, 36.2, "Antakya", "right"], [37.16, 36.2, "Aleppo", "right"], [36.55, 36.75, "Amik", "left"], [36.35, 35.6, "Missyaf", "right"], [33.4, 35.15, "Cyprus", "above"], [36.3, 33.5, "Damascus", "right"]]' aria-label="The eastern Mediterranean corner: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, those of 2023 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

## What the record says

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Destructive earthquakes of the Antakya region over two thousand years">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M68 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="68" cy="120" r="14" fill="var(--quake)" fill-opacity="0.75"/>
<text x="68" y="74" text-anchor="start" font-weight="bold">115</text>
<text x="68" y="88" text-anchor="start">Antioch · 7.5</text>
<path d="M170 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="170" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="170" y="148" text-anchor="middle" font-weight="bold">526</text>
<text x="170" y="162" text-anchor="middle">Antioch · 7.0</text>
<path d="M491 120V58" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="491" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="491" y="40" text-anchor="middle" font-weight="bold">1822</text>
<text x="491" y="54" text-anchor="middle">Aleppo · 7.0</text>
<path d="M504 120V178" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="504" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="504" y="182" text-anchor="middle" font-weight="bold">1872</text>
<text x="504" y="196" text-anchor="middle">Amik · 7.2</text>
<path d="M541 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="541" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="541" y="74" text-anchor="end" font-weight="bold">2023</text>
<text x="541" y="88" text-anchor="end">Pazarcık · 7.8</text>
</svg>
<figcaption>Some of the destructive earthquakes of the Antakya region. The long empty middle is partly a gap in this list, not only in the ground.</figcaption>
</figure>

<figure class="drawing">
<svg viewBox="0 0 600 166" role="img" aria-label="Bar chart of reported deaths for four historical earthquakes">
<text x="190" y="23" text-anchor="end" font-weight="bold">115</text>
<text x="190" y="38" text-anchor="end">Antioch</text>
<rect x="200" y="16" width="260" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">about 260,000</text>
<text x="190" y="61" text-anchor="end" font-weight="bold">526</text>
<text x="190" y="76" text-anchor="end">Antioch</text>
<rect x="200" y="54" width="250" height="20" rx="3" fill="var(--quake)"/>
<text x="456" y="69" text-anchor="start">250,000 to 300,000</text>
<text x="190" y="99" text-anchor="end" font-weight="bold">1822</text>
<text x="190" y="114" text-anchor="end">Aleppo</text>
<rect x="200" y="92" width="20" height="20" rx="3" fill="var(--quake)"/>
<text x="226" y="107" text-anchor="start">20,000 to 60,000</text>
<text x="190" y="137" text-anchor="end" font-weight="bold">1872</text>
<text x="190" y="152" text-anchor="end">Amik</text>
<rect x="200" y="130" width="3" height="20" rx="3" fill="var(--water)"/>
<text x="209" y="145" text-anchor="start">about 1,800</text>
</svg>
<figcaption>Reported deaths. Ancient figures cannot be checked and should be read as 'catastrophe', not as a count.</figcaption>
</figure>

A 140 km left-lateral fault branching off the Dead Sea Fault has been proposed as the source of 1822. The 1872 shock
probably broke part of the northern end of the Dead Sea Fault. Trenching suggests 115 may have been on
the Missyaf segment, in Syria; for 526 the fault is not known.

## What the record cannot say

- **Magnitudes** before instruments are worked out from where buildings fell. They can be wrong by
  half a unit or more.
- **The fault** is often a guess: damage follows soft ground and towns, not only the fault.
- **Silence** may mean no earthquake, or no writer, or a lost book.

Still, it is the only evidence of how often the large ones come.

## The stretches that have been quiet

South of the junction the Dead Sea Fault has long silences. Three stretches, with the slip rates
and last large earthquakes as reported:

<div class="demo budget-demo" data-stretches='[["Missyaf, Syria (since 1170)", 70, 6.9, 1170], ["Yammouneh, Lebanon (since 1202)", 180, 4.5, 1202], ["Jordan Valley (since 1033)", 110, 4.9, 1033]]'>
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

Lengths here are round assumptions of this page. Each stretch owes several metres: **enough for
magnitude 7 or more**, if it is locked and if nothing smaller has paid part of it.

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

On 20 February 2023, two weeks after the great shocks, a magnitude 6.3 struck near Antakya again,
on ground already broken and buildings already damaged.

## Where this comes from

Wikipedia's articles on the 115, 526, 1822 and 1872 earthquakes and on the Dead Sea Transform (read
December 2026); the 2023 events on the map are from the USGS catalogue.

## Exercises

1. A stretch loaded at 5 mm a year has been quiet for 800 years. What does it owe?
2. Why might damage be worst far from the fault?
3. Which of the three stretches would you trench first, and what would you look for?
