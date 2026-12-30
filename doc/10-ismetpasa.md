# İsmetpaşa: a fault that creeps

On 1 February 1944 the North Anatolian Fault broke for some 175 km through Bolu and Gerede, in an
earthquake of magnitude about 7.4. In 1957 a wall was built at the railway station of İsmetpaşa,
across the fault. In 1969 geologists visiting the old rupture found the wall bent. No earthquake
had done it. The fault was **creeping**, and it still is: the wall had moved half a metre by 2016,
and the railway needs straightening now and then.

This chapter takes the fault of chapter 4 and makes it a column of 120 blocks, one above the
other, that share stress through the rock. It asks why the top of a fault might creep while the
part below waits for the next earthquake.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/ismetpasa.js"></script>

## A column of patches

<div class="demo creeping-demo">
<canvas class="wall" role="img" aria-label="Surface slip since 1957, model and wall"></canvas>
<canvas class="depth" role="img" aria-label="Slip against depth, in the earthquake and after"></canvas>
<dl class="numbers"></dl>
<p>
<label>Strengthening down to <input type="range" data-name="depth" min="2" max="8" step="0.5" value="5"> <output></output></label>
<label>a − b at the top <input type="range" data-name="excess" min="-0.002" max="0.012" step="0.002" value="0.01"> <output></output></label>
</p>
</div>

1. **Read the wall.** The line is the model's slip at the surface, counted from 1957; the dots are
   the wall. It creeps fast at first and slower as the years pass.
2. **Look down the fault.** In the earthquake (red) the middle slips and the top hardly moves. In
   the years after (blue) the top catches up.
3. **Make $a - b$ negative.** The top now weakens like the rest: the earthquake breaks the surface
   and the creep slows to a fraction of what it was.
4. **Change the depth** of the strengthening rock. A thin lid is carried along when the fault
   below breaks. A thick one leaves less of the fault to break: the earthquakes are smaller and
   come sooner.

## Why it creeps

Chapter 4's rule was that a block can only jump if friction *falls* with speed, $a - b < 0$. Rock
that strengthens with speed, $a - b > 0$, resists being hurried, so it can only creep. Laboratory
work finds this in clay-rich gouge and in loose, shallow material.

So let $a - b$ change with depth. In the model it is positive in the top few kilometres, negative
from there to 14 km, and positive again below, where the rock is hot. The plates move 22 mm a year,
and everything below 24 km simply keeps up.

The middle locks. When it breaks, it throws stress upwards onto the top, which cannot jump and
gives way slowly instead: **afterslip**, fast in the first years and fading. Later, the plates'
own motion keeps the lid creeping.

## Sharing stress

A block had one spring. A patch in a column has one to every other patch: slip anywhere changes the
stress everywhere. For an elastic half-space with a vertical fault the change is known exactly,
patch by patch, and summing it is all the "rock" there is in the model:

```rust,ignore
{{#include ../crates/mech/src/fault.rs:stress}}
```

The friction on each patch is chapter 4's law, and the time step is chosen afresh each step, from
years between earthquakes to fractions of a second within one.

## How far to believe it

The solver was first set against a problem that earthquake scientists use to test their own codes,
the Southern California Earthquake Center's BP1. It gives the first earthquake at year 196, then
one every 76 to 78 years, and a slip speed of 0.40 m/s at 7.5 km, close to what the other codes
find (about 195, 78 and 0.35).

The İsmetpaşa settings are another matter. The depth of the strengthening rock, the sizes of
$a - b$ and $D_c$, and the normal stress were **chosen so that the creep after 1957 matches the
wall**. A match that was fitted is not evidence that the fault is built this way. And the model is
wrong in ways that matter:

- **Too little slip in all.** Offsets of trees, canals and the railway show that about 5 m has
  accumulated here since 1944. The model has about 1.6 m.
- **The first days.** Bilham and colleagues read the railway repairs as 3.7 m of offset at the
  surface within about two days, and argue that it arrived as very fast afterslip. In the model the
  surface has moved a few centimetres by then.
- **Earthquakes too often.** The model repeats every 75 years or so, which is why its line in the
  demo stops around 2019: its next earthquake arrives then, and none did. History suggests
  something like 260 years between them here.
- **One column.** Creep here varies along the fault, over more than 100 km. A depth section cannot
  show that.
- **A little too fast now.** From 2006 to 2016 the model creeps at about 9 mm a year. The
  measurements at the fault and from satellites give 6 to 8.
- **Smooth creep.** The real fault creeps in bursts of a few millimetres over days or weeks.

What survives is the mechanism: a lid that cannot jump, over a part that can, gives afterslip that
fades into steady creep. How deep the creep goes matters, because whatever creeps is not storing
slip for the next earthquake. Studies of the satellite and creepmeter data put it between about
3 and 7 km.

## Where this comes from

- R. Bilham and others, "Surface creep on the North Anatolian Fault at Ismetpasa, Turkey,
  1944–2016", *Journal of Geophysical Research*, 2016. The wall's offsets are from its table 1.
- Z. Çakir and others, "Creeping along the Ismetpasa section of the North Anatolian fault",
  *Earth and Planetary Science Letters*, 2005.
- B. Erickson and others, "The community code verification exercise for simulating sequences of
  earthquakes and aseismic slip", *Seismological Research Letters*, 2020.

## Exercises

1. If 5 km of a 14 km fault creeps at the full plate rate for ever, by how much does it reduce the
   next earthquake's moment, at equal slip below?
2. The wall crosses the fault at 66°. It is offset by 250 mm, measured square to the wall. How far
   has the fault slipped?
3. Why might a creepmeter 15 m long read less than satellites do?
