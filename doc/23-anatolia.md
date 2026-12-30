# All of Anatolia: pushed and pulled

Put a precise GPS receiver on bedrock, leave it for years, and you can watch the country move.
With Europe held still, Ankara drifts west about 2 cm a year and Crete slides south-west faster
still. Every fault in the last thirteen chapters is where those motions disagree.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/blocks.js"></script>

<figure class="drawing">
<svg viewBox="0 0 600 166" role="img" aria-label="Bar chart of average GPS speeds relative to Europe: Arabia 19, central Anatolia 20, south Aegean 31, north of the North Anatolian Fault 1 millimetres a year">
<text x="180" y="23" text-anchor="end" font-weight="bold">Arabia</text>
<text x="180" y="38" text-anchor="end">south-east of Turkey</text>
<rect x="190" y="16" width="165" height="20" rx="3" fill="var(--quake)"/>
<text x="361" y="31" text-anchor="start">about 19 mm a year, north</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">Central Anatolia</text>
<text x="180" y="76" text-anchor="end"></text>
<rect x="190" y="54" width="174" height="20" rx="3" fill="var(--calm)"/>
<text x="370" y="69" text-anchor="start">about 20, west</text>
<text x="180" y="99" text-anchor="end" font-weight="bold">South Aegean</text>
<text x="180" y="114" text-anchor="end"></text>
<rect x="190" y="92" width="270" height="20" rx="3" fill="var(--water)"/>
<text x="466" y="107" text-anchor="start">about 31, south-west</text>
<text x="180" y="137" text-anchor="end" font-weight="bold">North of the NAF</text>
<text x="180" y="152" text-anchor="end">Black Sea coast</text>
<rect x="190" y="130" width="11" height="20" rx="3" fill="var(--fg)"/>
<text x="207" y="145" text-anchor="start">about 1</text>
</svg>
<figcaption>Average measured speeds, with Europe held still. The farther south-west, the faster.</figcaption>
</figure>

## Pushed, or pulled?

**Pushed** from the east: Arabia drives north into Eurasia, and Anatolia is squeezed out sideways
between the [North](13-march.md) and [East](16-kahramanmaras.md) Anatolian faults.

**Pulled** from the south-west: the Mediterranean floor sinks at the [Hellenic arc](19-crete.md) and
draws the Aegean after it. That the speed **grows** toward the trench is the sign of pulling: a push
alone would fade with distance.

## Is it one plate?

A rigid plate on a sphere can only turn about some axis. So fit one turning to a group of stations
and see what is left over. Little left over means the group moves as one piece.

<div class="demo blocks-demo">
<canvas class="ground" style="height:380px" role="img" aria-label="Map of GPS velocities with the best rigid turning of the chosen group"></canvas>
<dl class="numbers"></dl>
<p>
<label>Fit one turning to <select data-name="block"></select></label>
<label><input type="checkbox" data-name="left"> Show what is left over</label>
</p>
</div>

1. **Central Anatolia** fits to about 1.4 mm a year: close to rigid. It turns counterclockwise
   about a point near the Nile delta.
2. **Western Anatolia with the south Aegean** leaves 3.5. Tick the box: the leftovers are not random,
   they point apart. The crust is [stretching](21-grabens.md).
3. **All of it as one piece** leaves nearly 5. Anatolia and the Aegean are not a single plate.

The solver is ordinary least squares with three unknowns:

```rust,ignore
{{#include ../crates/mech/src/block.rs:fit}}
```

**What it cannot do.** It does not find where the block boundaries are: you choose the groups. Near a
locked fault, stations bend with the elastic strain, which counts here as misfit. Stations are many
in Greece and fewer in eastern Turkey, and their records differ in length. Only stations with three
years or more, known to better than 1 mm a year, are kept.

## Where this comes from

Station velocities: Nevada Geodetic Laboratory, computed with the method of G. Blewitt, C. Kreemer,
W. C. Hammond and J. Gazeaux, "MIDAS robust trend estimator for accurate GPS station velocities
without step detection", *Journal of Geophysical Research* 121, 2016 (read December 2026).

## Exercises

1. A plate turns 1.3° in a million years. How fast does a point 1,000 km from the pole move?
2. Why can two stations not tell you that a region is rigid?
3. What would the leftovers look like across a locked strike-slip fault?
