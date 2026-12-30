# Waves and resonance

In 1985 an earthquake 350 km away wrecked buildings in Mexico City. The worst damage was where the
city stands on the soft clay of an old lake, and among buildings of middling height, roughly six to
fifteen storeys. Soft ground had picked out one frequency and amplified it, and those buildings
happened to sway at that frequency too.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/waves.js"></script>

## Shake the ground

The rock under a layer of soft ground shakes sideways. What does the surface do?

<div class="demo column-demo">
<p>
<button type="button" data-scene="site" aria-pressed="true">A building site</button>
<button type="button" data-scene="basin" aria-pressed="false">A sedimentary basin</button>
</p>
<canvas class="sketch" role="img" aria-label="A column of soft ground on rock, swaying"></canvas>
<canvas class="spectrum" role="img" aria-label="Amplification against frequency"></canvas>
<dl class="numbers"></dl>
<p>
<label>Frequency <input type="range" data-name="frequency" min="0.05" max="5" step="0.01" value="0.6"> <output></output></label>
<button type="button" class="resonate">Go to resonance</button>
<button type="button" class="pause">Pause</button>
</p>
<p>
<label>Impedance, soil / rock <input type="range" data-name="contrast" min="0.05" max="1" step="0.01" value="0.2"> <output></output></label>
<label>Damping <input type="range" data-name="damping" min="0" max="0.2" step="0.01" value="0.05"> <output></output></label>
<label>Speed of the top third <input type="range" data-name="top" min="0.3" max="1" step="0.05" value="1"> <output></output></label>
<label>Storeys <input type="range" data-name="storeys" min="1" max="40" step="1" value="4"> <output></output></label>
</p>
</div>

1. **Go to resonance,** then change the number of storeys until the roof moves most.
2. **Switch to the basin.** The curve keeps its shape. Only the frequencies on its axis change.
3. **Set the impedance to 1.** Soil and rock are then alike, and nothing is amplified.
4. **Remove the damping.** The peaks all reach the same height.

## The wave equation

Sideways motion $u(z,t)$ shears the ground. A thin slice is accelerated by the difference in shear
stress $\tau$ between its two faces, and elastic ground answers a shear strain $\partial u/\partial
z$ with a stress proportional to it, through the **shear modulus** $G$:

$$\rho\,\frac{\partial^2 u}{\partial t^2} = \frac{\partial \tau}{\partial z},
\qquad \tau = G\,\frac{\partial u}{\partial z}$$

The first is conservation of momentum, now with something moving. The second is the constitutive
law of chapter 1 again: elasticity. Together, in uniform ground, they say that shapes travel at the
**shear-wave speed** $V = \sqrt{G/\rho}$.

## Why one frequency

Waves come up through the rock, pass into the soil, reflect at the free surface and come back
down. At the soil's base most of the returning wave is sent up again. When the trip down and up
takes just the right time, each new wave adds to the ones already bouncing. For a layer of depth
$H$ the first time this happens is at

$$f_0 = \frac{V}{4H}$$

where a quarter of a wavelength fits in the layer. How much is trapped depends on the
**impedance ratio**, $\alpha = \rho_s V_s / \rho_r V_r$. Without damping, the surface moves

$$A(f) = \frac{1}{\sqrt{\cos^2 kH + \alpha^2 \sin^2 kH}}, \qquad k = \frac{2\pi f}{V_s}$$

times as much as bare rock would. At resonance that is $1/\alpha$. Damping, with ratio $\xi$,
lowers the first peak to about $1/(\alpha + \pi\xi/2)$, and higher peaks more.

As in chapter 1, the scale has gone: $A$ depends on $f/f_0$, $\alpha$ and $\xi$. Thirty metres of
soil and a kilometre and a half of sediment differ only in what $f_0$ is.

The solver follows the rising and falling waves from the surface down, layer by layer, matching
displacement and stress at each interface:

```rust,ignore
{{#include ../crates/mech/src/waves.rs:recursion}}
```

## The building

A building sways at a frequency of its own. A rough rule for framed buildings is a period of a
tenth of a second per storey. Here it is one mass on one spring, with 5 % damping: shake its base
near its own frequency and it moves about ten times as much. The ground's gain and the building's
gain **multiply**, which is why matching them is so dangerous, and why a designer asks about the
site before choosing the structure.

## Waves in a cross-section

Ground is rarely flat layers. Below, a half-ellipse of soft ground sits in rock. Click anywhere to
set off a pulse there.

<div class="demo field-demo">
<p>
<button type="button" data-place="channel" aria-pressed="true">A buried channel</button>
<button type="button" data-place="valley" aria-pressed="false">A sedimentary valley</button>
</p>
<canvas class="field" role="img" aria-label="Waves spreading through a cross-section"></canvas>
<canvas class="shake" role="img" aria-label="Strongest shaking along the surface"></canvas>
<dl class="numbers"></dl>
<p>
<button type="button" class="send">Send the pulse again</button>
<button type="button" class="finish">Skip to the end</button>
</p>
<p>
<label>Speed in soft ground <input type="range" data-name="speed" min="0.25" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Width <input type="range" data-name="width" min="20" max="100" step="5" value="60"> <output></output></label>
<label>Depth <input type="range" data-name="depth" min="10" max="60" step="5" value="30"> <output></output></label>
</p>
</div>

1. **Watch the surface above the soft ground.** It shakes harder than the rock beside it, and goes
   on shaking after the pulse has passed: the waves are caught.
2. **Set the speed to 1.** The valley vanishes, and the shaking is smooth.
3. **Put the source off to one side.** Waves turn in from the valley's edge and can add to those
   from below. Edge effects of this kind are thought to have shaped the band of worst damage in
   Kobe in 1995.

The grid is stepped forward in time, each cell pulled by its four neighbours:

```rust,ignore
{{#include ../crates/mech/src/waves.rs:leapfrog}}
```

## What the model leaves out

- **Only one kind of wave.** These are shear waves moving the ground in and out of the page (in the
  column, side to side). Earthquakes also send compression waves and surface waves.
- **Soil is not linear.** Under strong shaking it softens and damps more, which shifts and lowers
  the peak. Loose wet sand can liquefy, which is chapter 5's subject.
- **The column shakes straight up and down the layers.** Real waves arrive at an angle.
- **The building does not push back** on the ground, and has only one way of swaying.
- **The cross-section is small and two-dimensional.** Its sides absorb waves well, not perfectly.
  It has no damping, and its pulse comes from a line, not from a slipping fault.

The values for ground are typical ones chosen for illustration, not measurements of any site.

## Checks

The layer solver is compared with the closed form above, and the grid with two things it must do:
keep its energy in a closed box, and carry a pulse at speed $V$.

## Exercises

1. A site has 20 m of clay with $V = 100$ m/s. What is $f_0$? Which buildings should worry?
2. Why do higher resonances sit at odd multiples $3f_0$, $5f_0$?
3. With $\alpha = 0.2$ and $\xi = 0.05$, estimate the first peak, then check it in the demo.
4. In the cross-section, halve the speed of the soft ground. Why does the shaking last longer?
