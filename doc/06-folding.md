# Folding

Squeeze a sandwich panel along its length and its thin steel skin breaks into small regular
ripples. Squeeze a hard layer of rock buried in softer rock for a few hundred thousand years and it
folds, in waves as regular. Both pick a wavelength by the same law.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/fold.js"></script>

## Squeeze it

<div class="demo fold-demo">
<p>
<button type="button" data-scene="panel" aria-pressed="true">A panel's skin on foam</button>
<button type="button" data-scene="rock" aria-pressed="false">A layer in rock</button>
</p>
<canvas class="layer" role="img" aria-label="The squeezed layer"></canvas>
<p class="warning" hidden>Too steep now for this theory: take the shape as a sketch.</p>
<canvas class="choice" role="img" aria-label="Which wavelength is preferred"></canvas>
<dl class="numbers"></dl>
<p>
<label><span></span> <input type="range" data-name="ratio" min="1.3" max="5" step="0.1" value="4.6"> <output></output></label>
<label>Squeeze <input type="range" data-name="strain" min="0" max="1" step="0.01" value="0.5"> <output></output></label>
<button type="button" class="seed">Another rough layer</button>
</p>
</div>

1. **Squeeze the panel slowly from zero.** Nothing at all, then wrinkles that grow quickly.
2. **Squeeze the rock.** There is no threshold. Some ripples simply grow faster than others.
3. **Try another rough layer.** The details change and the wavelength stays.
4. **Stiffen the layer a thousandfold.** The wavelength grows only tenfold.

## A competition

A layer under compression $P$ along its length gets out of the way by bending sideways. Two things
resist:

- **its own bending,** which hates short waves (chapter 1's $D\\,w''''$), and
- **the surround,** which must be pushed aside, and hates long ones.

In between is a wavelength that costs least. For a skin or layer of thickness $h$,

$$\lambda = 2\pi h \left(\frac{R}{3n}\right)^{1/3}$$

where $n$ counts the sides the surround presses on (one for a skin, two for a buried layer) and $R$
is how much stiffer the layer is. The cube root is why the wavelength is so steady: ground a
thousand times more contrasted folds only ten times longer.

## Elastic or viscous

**Elastic.** The panel stores energy and gives it back. Below a **critical strain**

$$\varepsilon_c = \frac14\left(\frac{3nE_s}{E_f}\right)^{2/3}$$

flat is stable. Above it, wrinkles of height $h\sqrt{\varepsilon/\varepsilon_c - 1}$ appear. Here
$E_f$ and $E_s$ are the plane-strain stiffnesses of face and core. Engineers call this **face
wrinkling** and design to stay below it.

**Viscous.** Over geological time rock flows. A viscous layer resists the *rate* of bending, not
the amount, so no load is too small: every ripple grows, at its own rate. M. A. Biot worked this
out around 1960. The fastest ripple wins because growth is exponential, and it wins from whatever
roughness was there:

```rust,ignore
{{#include ../crates/mech/src/fold.rs:growth}}
```

So the geometry is the same and the history is not. Which of the two a rock does depends on how
long you watch it, which is what the **Deborah number** of chapter 8 measures: fast, it breaks or
springs back; slowly, it flows.

## What the model leaves out

- **Small ripples only.** The viscous part is linear theory. Real folds tighten, overturn and
  stack, which needs a full calculation of the flow. The demo stops each ripple's growth and warns
  you.
- **Thin layers and large contrasts.** Below a viscosity ratio of about 50 the layer mostly
  thickens, and thin-plate theory is poor.
- **Simple viscosity.** Rock's flow is strongly nonlinear: chapter 8.
- **Faults.** Cold rock near the surface breaks rather than folds.
- **Mountain belts** are not single folding layers. Much of their shortening is by thrust faults,
  which is chapter 7.

## Checks

The preferred wavelength and the critical strain are compared with a brute-force search over
wavelengths, and the simulated rock layer is checked to fold near the preferred wavelength.

## Exercises

1. A 0.5 mm steel face sits on foam 40 000 times less stiff. What wavelength, and at what stress?
2. Why does a buried layer ($n = 2$) wrinkle shorter than a skin of the same ground?
3. Folds in a 1 m quartz vein are 16 m apart. What viscosity ratio does that suggest?
