# Stick-slip

A door creaks, a bow draws a note from a string, a fault lies quiet for a century and then moves
several metres in a minute. In each, something is pulled steadily through something springy, and
answers in jumps.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/stick.js"></script>

## Pull the block

The far end of the spring moves at a constant, very low speed.

<div class="demo stick-demo">
<p>
<button type="button" data-scene="joint" aria-pressed="true">A creaking joint</button>
<button type="button" data-scene="fault" aria-pressed="false">A fault</button>
</p>
<canvas class="sketch" role="img" aria-label="A block on the ground, pulled through a spring"></canvas>
<canvas class="force" role="img" aria-label="Spring stress against time"></canvas>
<canvas class="speed" role="img" aria-label="Sliding speed against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Spring stiffness <input type="range" data-name="stiffness" min="0.2" max="2" step="0.05" value="0.5"> <output></output></label>
<label>Weakening, b − a <input type="range" data-name="excess" min="-0.0035" max="0.0065" step="0.001" value="0.0045"> <output></output></label>
<button type="button" class="pause">Pause</button>
</p>
</div>

1. **Stiffen the spring** past the critical value. The jumps die out and the block creeps.
2. **Make $b - a$ negative.** Now friction *rises* with speed, and no spring however soft makes it
   jump.
3. **Soften the spring.** Slips become rarer and larger.
4. **Switch to the fault.** The same sawtooth appears, with decades where there were minutes. It
   fits in fewer cycles: the fault's speed has many more factors of ten to climb in a slip, so each
   drop in stress is deeper and takes longer to wind up again.

## Friction is not one number

Chapter 3 gave friction a single coefficient. Laboratory experiments on rock, and on many other
surfaces, show that it depends a little on the speed of sliding and on the history of the contact.
The **rate-and-state** laws of J. Dieterich and A. Ruina write it as

$$\mu = \mu_0 + a \ln\frac{V}{V_0} + b \ln\frac{V_0\,\theta}{D_c},
\qquad \frac{d\theta}{dt} = 1 - \frac{V\theta}{D_c}$$

$V$ is the sliding speed. $\theta$ is the **state**, roughly the age of the present contacts: it
grows while the surfaces rest, and is renewed after sliding about a distance $D_c$. So there are
two effects:

- **At once,** sliding faster raises friction, by $a \ln(V/V_0)$.
- **Soon after,** faster sliding means younger contacts, which lowers it by $b \ln(V/V_0)$.

In steady sliding $\theta = D_c/V$, and

$$\mu_{ss} = \mu_0 + (a - b)\ln\frac{V}{V_0}$$

If $b > a$, friction falls as speed rises: **velocity weakening**. The changes are small, a few
parts in a hundred of $\mu$, and they decide between creep and earthquakes.

## When does it jump?

Weakening alone is not enough. If the block speeds up, the spring unloads. A stiff spring unloads
faster than friction weakens, and the disturbance dies. Ruina found the dividing line: steady
sliding is unstable when the stiffness $k$ (stress per metre of stretch) is below

$$k_{cr} = \frac{\sigma\,(b - a)}{D_c}$$

A fault has no spring, but the rock around a slipping patch of size $L$ is one, with $k \approx
G/L$, where $G$ is the shear modulus. Small patches are held by stiff surroundings and can only
creep. A patch must exceed about $G D_c / \sigma(b-a)$ to run away. That is why size matters.

## The equations solved

The block has no mass here. The spring's stress is met by friction, plus a term $\eta V$ for the
stress carried off as waves, which is what limits the speed of a slip:

```rust,ignore
{{#include ../crates/mech/src/slider.rs:rates}}
```

The time step shrinks by many orders of magnitude during a slip, and grows again while stuck.

## What the model leaves out

- **One block.** A real fault is a surface, on which slip starts in one place and spreads. Models
  of that kind are what earthquake scientists compare in the SCEC community benchmarks, and they
  are beyond this page.
- **Perfect regularity.** Real earthquake intervals are irregular, and earthquakes are not
  predictable from this.
- **$D_c$ on real faults** is poorly known. Laboratory values are micrometres. The 5 cm used for
  the fault is a choice that gives a plausible cycle, not a measurement.
- **A creaking joint** also involves the vibration of the parts, which needs their mass.
- **Heat and water.** A fast slip heats the fault and pressurises its water, weakening it much more
  than this law says.

## Checks

The solver is compared with three exact results: the change of friction after a step in speed,
$(a-b)\ln(V_2/V_1)$; decay of a small disturbance just above $k_{cr}$ and growth just below; and
no sudden slips when $a > b$.

## Exercises

1. A fault creeps at some places and locks at others. In terms of $a - b$, what differs?
2. How does the time between slips depend on the stiffness? On the speed of the pull?
3. With $G = 30$ GPa, $\sigma = 50$ MPa, $b - a = 0.0045$ and $D_c = 5$ cm, how large must a patch
   be to slip suddenly?
