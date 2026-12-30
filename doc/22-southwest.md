# The south-west corner

In the south-west, two regimes meet. Off the coast, the Mediterranean floor dives under the
Aegean, as at [Crete](19-crete.md). On land, the crust is [stretching](21-grabens.md). Between
Rhodes and Dinar the ground shows both.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>

<div class="demo map-demo" data-bounds="26.8,35.9,31.2,38.5" data-since="2017" data-until="2017" data-marks='[[27.43, 37.03, "Bodrum", "above"], [27.29, 36.89, "Kos", "below"], [29.1, 36.62, "Fethiye", "below"], [30.29, 37.72, "Burdur", "above"], [30.17, 38.07, "Dinar", "above"], [28.2, 36.4, "Rhodes", "below"]]' aria-label="South-west Turkey: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, 2017 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 166" role="img" aria-label="Bar chart of magnitudes of the Burdur, Fethiye, Dinar and Kos–Bodrum earthquakes">
<text x="180" y="23" text-anchor="end" font-weight="bold">1914 Burdur</text>
<text x="180" y="38" text-anchor="end">Ms</text>
<rect x="190" y="16" width="259" height="20" rx="3" fill="var(--quake)"/>
<text x="455" y="31" text-anchor="start">7.0</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">1957 Fethiye</text>
<text x="180" y="76" text-anchor="end">pair, Mw</text>
<rect x="190" y="54" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="69" text-anchor="start">7.1 and 7.3</text>
<text x="180" y="99" text-anchor="end" font-weight="bold">1995 Dinar</text>
<text x="180" y="114" text-anchor="end">Mw</text>
<rect x="190" y="92" width="229" height="20" rx="3" fill="var(--quake)"/>
<text x="425" y="107" text-anchor="start">6.2</text>
<text x="180" y="137" text-anchor="end" font-weight="bold">2017 Kos–Bodrum</text>
<text x="180" y="152" text-anchor="end">Mw</text>
<rect x="190" y="130" width="244" height="20" rx="3" fill="var(--water)"/>
<text x="440" y="145" text-anchor="start">6.6</text>
</svg>
<figcaption>The south-west corner's recent large ones. Blue: under the sea.</figcaption>
</figure>

## Three checks against the ground

A model of a normal fault says how far the surface should drop. Three earthquakes left something to
compare it with:

<div class="demo dip-demo" data-cases='[["Burdur 1914", 0.5, 15, 50, -2.4, 0, 0, 30], ["Dinar 1995", 0.5, 12, 45, -0.5, 0, 0, 30], ["Kos–Bodrum 2017", 0.5, 11, 45, -1.2, 0, 0, 30]]'>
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

| Earthquake | Reported | What the demo's slip was chosen to match |
|---|---|---|
| Burdur 1914 | lake shore sank up to 1.5 m along 23 km | the drop |
| Dinar 1995 | 25 to 30 cm of vertical offset on 10 km of surface break | roughly the drop |
| Kos–Bodrum 2017 | wave run-up 1.9 m | nothing: its slip is assumed |

The slips were **chosen** to give those drops, so this is not a test of the model. It does show what
slip each observation asks for: a couple of metres at Burdur, much less at Dinar.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

Two details from Dinar are worth keeping. It had foreshocks for a week, which then went quiet about
two days before. And damage was worse on water-saturated river sediment, as at
[Antakya](11-antakya.md).

## Unsettled

Faults run from the sea trench north-east toward Burdur. Whether they form one through-going
**Fethiye–Burdur fault zone** that slides sideways, or a set of separate normal faults, has been
argued for years. A cross-section cannot help with that.

## Where this comes from

Wikipedia's articles on the 1914 Burdur, 1957 Fethiye, 1995 Dinar and 2017 Aegean Sea earthquakes
(read December 2026).

## Exercises

1. Why does a lake shore make a good measuring instrument?
2. The 2017 wave reached 1.9 m from a shock of 6.6. Why can a small sea floor movement make a
   noticeable wave in a bay?
3. What would sideways motion leave on the ground that up-and-down motion would not?
