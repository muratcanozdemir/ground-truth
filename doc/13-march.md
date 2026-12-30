# 1939 to 1999: the march west

In December 1939 the North Anatolian Fault broke for some 360 km west of Erzincan, and about
33,000 people died. Over the next sixty years the fault broke again and again, mostly each time a
stretch further **west**, until İzmit and Düzce in 1999.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/march.js"></script>

<figure class="drawing">
<svg viewBox="0 0 620 336" role="img" aria-label="Ruptures of 1939 to 1999 drawn by place and date: each starts about where the one before ended, further west">
<rect x="391" y="30" width="130" height="18" rx="4" fill="var(--quake)"/>
<text x="385" y="44" text-anchor="end">1939 Erzincan</text>
<rect x="404" y="62" width="22" height="18" rx="4" fill="var(--quake)"/>
<text x="398" y="76" text-anchor="end">1942 Niksar</text>
<rect x="305" y="94" width="99" height="18" rx="4" fill="var(--quake)"/>
<text x="299" y="108" text-anchor="end">1943 Tosya</text>
<rect x="223" y="126" width="81" height="18" rx="4" fill="var(--quake)"/>
<text x="311" y="140" text-anchor="start">1944 Bolu–Gerede</text>
<rect x="207" y="166" width="16" height="18" rx="4" fill="var(--quake)"/>
<text x="229" y="180" text-anchor="start">1957 Abant</text>
<rect x="185" y="200" width="33" height="18" rx="4" fill="var(--quake)"/>
<text x="224" y="214" text-anchor="start">1967 Mudurnu</text>
<rect x="158" y="246" width="51" height="18" rx="4" fill="var(--quake)"/>
<text x="215" y="260" text-anchor="start">1999 Aug İzmit</text>
<rect x="209" y="276" width="22" height="18" rx="4" fill="var(--quake)"/>
<text x="237" y="290" text-anchor="start">1999 Nov Düzce</text>
<path d="M30 310H590" stroke="var(--fg)" stroke-width="1" fill="none"/>
<circle cx="63" cy="310" r="3" fill="var(--fg)"/>
<text x="63" y="328" text-anchor="middle">Ganos</text>
<circle cx="138" cy="310" r="3" fill="var(--fg)"/>
<text x="138" y="328" text-anchor="middle">İstanbul</text>
<circle cx="232" cy="310" r="3" fill="var(--fg)"/>
<text x="232" y="328" text-anchor="middle">Bolu</text>
<circle cx="319" cy="310" r="3" fill="var(--fg)"/>
<text x="319" y="328" text-anchor="middle">Tosya</text>
<circle cx="424" cy="310" r="3" fill="var(--fg)"/>
<text x="424" y="328" text-anchor="middle">Niksar</text>
<circle cx="518" cy="310" r="3" fill="var(--fg)"/>
<text x="518" y="328" text-anchor="middle">Erzincan</text>
<circle cx="572" cy="310" r="3" fill="var(--fg)"/>
<text x="572" y="328" text-anchor="middle">Karlıova</text>
<rect x="84" y="296" width="69" height="10" fill="var(--water)" fill-opacity="0.6"/>
<rect x="525" y="296" width="40" height="10" fill="var(--water)" fill-opacity="0.6"/>
<text x="119" y="290" text-anchor="middle" font-weight="bold">not broken</text>
<text x="545" y="290" text-anchor="middle" font-weight="bold">not broken</text>
</svg>
<figcaption>East is on the right, time runs down. Each bar is one rupture. Blue: stretches that did not break in this run.</figcaption>
</figure>

## Why next door?

A fault that slips gives up stress where it slipped. That stress does not vanish: much of it moves
to the rock just beyond the two ends. If the fault there was already near its limit, a little more
can be enough.

The measure is the **Coulomb stress change** on the neighbouring fault:

$$\Delta \text{CFS} = \Delta\tau + \mu \, \Delta\sigma_n$$

the shear stress added in the direction the fault slips, plus friction times how much the fault was
unclamped. Positive brings it closer to failure.

## Play the sequence

<div class="demo march-demo">
<canvas class="ground" role="img" aria-label="Map of northern Turkey coloured by stress change, with the broken stretches of the fault"></canvas>
<canvas class="curve" role="img" aria-label="Stress change along the fault"></canvas>
<dl class="numbers"></dl>
<p>
<label>Earthquakes so far <input type="range" data-name="count" min="0" max="8" step="1" value="1"> <output></output></label>
<label>Friction <input type="range" data-name="friction" min="0" max="0.8" step="0.05" value="0.4"> <output></output></label>
</p>
</div>

1. **After 1939**, the fault is orange beyond both ends: toward Niksar in the west and toward
   Karlıova in the east.
2. **Step forward.** Each time, the "stress already added" on the stretch about to break is
   positive. That stays true for any friction on the slider.
3. **After all eight**, look at the two ends: the Sea of Marmara, south of İstanbul, and the fault
   east of Erzincan. They are the next two chapters.

The blue shadows beside a rupture are places where stress *fell*: a fault there was made safer.

## The calculation

Each rupture is a chain of edge dislocations in an elastic sheet, with slip largest in the middle
and falling to nothing at the ends:

```rust,ignore
{{#include ../crates/mech/src/transfer.rs:dislocation}}
```

It is checked against the exact answer for a crack, inside it and ahead of its tips, for balance of
forces, and for not caring which way the map is turned.

| Rupture | Slip used | Where the number comes from |
|---|---|---|
| 1939 | 4 m | assumed; published figures range widely |
| 1942 | 1.5 m | assumed |
| 1943 | 2.5 m | "2–3 m in some places" |
| 1944 | 4.4 m | reported average |
| 1957, 1967 | 1 m, 1.5 m | assumed |
| 1999 İzmit | 3 m | assumed; maximum reported 5.2 m |
| 1999 Düzce | 3 m | reported average |

**What it cannot do.**

- It is flat: every rupture goes down for ever. Real ones stop about 15 km deep, so stress far from
  a rupture is **too large** here, and the MPa are rough.
- The ruptures are straight lines between towns, not surveyed traces. 1942's extent in particular is
  approximate.
- It says nothing about *when*. After 1943 the next came in ten weeks; after 1967 the fault beside
  İzmit waited 32 years.
- Stress from the slow loading of the plates, and from the ground creeping or flowing after each
  quake, is left out.
- A positive number is not a forecast.

## Where this comes from

- The idea and the first full calculation: R. S. Stein, A. A. Barka and J. H. Dieterich,
  "Progressive failure on the North Anatolian fault since 1939 by earthquake stress triggering",
  *Geophysical Journal International* 128, 1997. This chapter's solver is its own and much simpler.
- Dates, lengths, slips and deaths: Wikipedia's articles on the eight earthquakes (read December
  2026), which cite, among others, Ayhan and Koçyiğit (2010) for 1944 and Akyüz et al. (2002) for
  Düzce. Where articles disagree, treat the figures as rough.

## Exercises

1. A rupture relieves 3 MPa and neighbouring faults gain 0.3 MPa. If the plates add about
   0.02 MPa a year, by how many years is a neighbour advanced?
2. Why does a fault right beside a rupture, parallel to it, end up safer?
3. The westward march is not perfect: find the step that went east.
