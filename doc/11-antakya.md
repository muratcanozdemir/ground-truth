# Antakya: the ground under the city

At 04:17 on 6 February 2023 the East Anatolian Fault system broke for about 300 km, in an
earthquake of magnitude 7.8. Antakya, at the south-western end, was devastated. This chapter asks
what the ground under the city had to do with it, using the layered ground of
[chapter 2](02-waves.md).

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/site.js"></script>

<div class="demo map-demo" data-bounds="34.6,35.6,39.4,38.6" data-since="2023" data-until="2023" data-marks='[[36.16,36.2,"Antakya","left"],[37.38,37.07,"Gaziantep","right"],[36.93,37.58,"Kahramanmaraş","above"],[37.04,37.23,"the break began","right"]]' aria-label="South-east Turkey: faults and the large earthquakes of 2023">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over in 2023 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

## Seven instruments, one city

Turkey's disaster agency, AFAD, runs accelerometers across the country. Several stood in and next
to Antakya, all 12 to 18 km from the part of the fault that broke.

<figure class="drawing">
<svg viewBox="0 0 600 345" role="img" aria-label="Map of seven strong-motion stations in Antakya with circles sized by peak acceleration, from 0.36 g to 1.39 g">
<circle cx="330" cy="179" r="20.5" fill="var(--water)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="379" cy="60" r="20.2" fill="var(--quake)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="224" cy="63" r="26.8" fill="var(--water)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="243" cy="150" r="27.8" fill="var(--calm)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="231" cy="290" r="29.6" fill="var(--water)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="344" cy="290" r="14.9" fill="var(--water)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<circle cx="377" cy="215" r="18.2" fill="var(--calm)" fill-opacity="0.5" stroke="var(--fg)" stroke-width="1"/>
<text x="330" y="177" text-anchor="middle" font-weight="bold">3123</text>
<text x="330" y="192" text-anchor="middle">0.67 g</text>
<text x="379" y="58" text-anchor="middle" font-weight="bold">3124</text>
<text x="379" y="73" text-anchor="middle">0.65 g</text>
<text x="224" y="61" text-anchor="middle" font-weight="bold">3125</text>
<text x="224" y="76" text-anchor="middle">1.14 g</text>
<text x="243" y="148" text-anchor="middle" font-weight="bold">3126</text>
<text x="243" y="163" text-anchor="middle">1.23 g</text>
<text x="231" y="288" text-anchor="middle" font-weight="bold">3129</text>
<text x="231" y="303" text-anchor="middle">1.39 g</text>
<text x="344" y="288" text-anchor="middle" font-weight="bold">3131</text>
<text x="344" y="303" text-anchor="middle">0.36 g</text>
<text x="377" y="213" text-anchor="middle" font-weight="bold">3132</text>
<text x="377" y="228" text-anchor="middle">0.52 g</text>
<path d="M20 330h44m0 -5v10m-44 -10v10" stroke="var(--fg)" stroke-width="2" fill="none"/>
<text x="20" y="318" text-anchor="start">1 km</text>
<text x="580" y="20" text-anchor="end">north ↑</text>
<circle cx="440" cy="300" r="6" fill="var(--quake)" fill-opacity="0.6"/>
<text x="452" y="304" text-anchor="start">Vs30 under 300 m/s</text>
<circle cx="440" cy="318" r="6" fill="var(--calm)" fill-opacity="0.6"/>
<text x="452" y="322" text-anchor="start">300 to 400</text>
<circle cx="440" cy="336" r="6" fill="var(--water)" fill-opacity="0.6"/>
<text x="452" y="340" text-anchor="start">over 400</text>
</svg>
<figcaption>Seven instruments within a few kilometres of each other on 6 February 2023. Area of a circle: peak horizontal acceleration. Colour: how fast shear waves travel in the top 30 m.</figcaption>
</figure>

They did not record the same earthquake. The weakest peak was 0.36 g and the strongest 1.39 g,
nearly four times as much, within a few kilometres. The usual first guess is soft ground. The
usual measure of softness is **Vs30**, the average speed of shear waves in the top 30 m.

<figure class="drawing">
<svg viewBox="0 0 600 245" role="img" aria-label="Bar chart of peak acceleration against ground stiffness: the softest station is in the middle, a fairly stiff one is highest">
<text x="80" y="44" text-anchor="end">283 m/s</text>
<rect x="90" y="30" width="172" height="20" rx="3" fill="var(--quake)"/>
<text x="268" y="45" text-anchor="start">0.65 g · station 3124</text>
<text x="80" y="74" text-anchor="end">350 m/s</text>
<rect x="90" y="60" width="327" height="20" rx="3" fill="var(--calm)"/>
<text x="423" y="75" text-anchor="start">1.23 g · station 3126</text>
<text x="80" y="104" text-anchor="end">377 m/s</text>
<rect x="90" y="90" width="139" height="20" rx="3" fill="var(--calm)"/>
<text x="235" y="105" text-anchor="start">0.52 g · station 3132</text>
<text x="80" y="134" text-anchor="end">447 m/s</text>
<rect x="90" y="120" width="369" height="20" rx="3" fill="var(--water)"/>
<text x="465" y="135" text-anchor="start">1.39 g · station 3129</text>
<text x="80" y="164" text-anchor="end">448 m/s</text>
<rect x="90" y="150" width="303" height="20" rx="3" fill="var(--water)"/>
<text x="399" y="165" text-anchor="start">1.14 g · station 3125</text>
<text x="80" y="194" text-anchor="end">470 m/s</text>
<rect x="90" y="180" width="177" height="20" rx="3" fill="var(--water)"/>
<text x="273" y="195" text-anchor="start">0.67 g · station 3123</text>
<text x="80" y="224" text-anchor="end">567 m/s</text>
<rect x="90" y="210" width="94" height="20" rx="3" fill="var(--water)"/>
<text x="190" y="225" text-anchor="start">0.36 g · station 3131</text>
<text x="80" y="16" text-anchor="end" font-weight="bold">Vs30</text>
<text x="90" y="16" text-anchor="start" font-weight="bold">Peak horizontal acceleration</text>
</svg>
<figcaption>The same seven, from the softest ground at the top to the stiffest at the bottom. If softness alone decided, the bars would shrink steadily downwards.</figcaption>
</figure>

Vs30 does not put them in order. It is one number for 30 m of ground. It says nothing about what
lies deeper, about the shape of the valley, or about which way the waves arrived.

## What layers do

Chapter 2 showed that soft ground over rock does not amplify everything: it picks frequencies. A
layer of thickness $H$ with shear speed $V$ rings first at

$$f_0 = \frac{V}{4H}$$

A building has its own frequency too, very roughly $10/N$ Hz for $N$ storeys. When the two meet,
the building is driven where the ground is loudest.

<div class="demo site-demo" data-peaks="2.4,5.3">
<canvas class="plot spectrum" role="img" aria-label="Ground amplification against frequency, with the building's frequency marked"></canvas>
<dl class="numbers"></dl>
<p>
<label>Soft ground, depth <input type="range" data-name="depth" min="10" max="200" step="2" value="36"> <output></output></label>
<label>Shear speed <input type="range" data-name="speed" min="150" max="600" step="10" value="350"> <output></output></label>
<label>Storeys <input type="range" data-name="storeys" min="1" max="15" step="1" value="5"> <output></output></label>
</p>
</div>

1. **Start where it is:** 350 m/s and 36 m ring at about 2.4 Hz. That is one of the two peaks
   measured at station 3126 (dashed lines, 2.4 and 5.3 Hz).
2. **Deepen the ground.** The peaks move down, towards taller buildings.
3. **Change the storeys** and watch how much the ground under *that* building is amplified.

The dashed lines come from comparing the horizontal and vertical shaking at one station (HVSR).
That shows at which frequencies a site rings, not by how much. And 36 m was chosen to make 350 m/s
ring at 2.4 Hz: it is not a measured depth.

## What one column leaves out

- **The valley has sides.** Antakya lies on river and basin sediments between hills. Waves that
  enter a basin are trapped and reflected within it, and can arrive twice. A column has no sides.
- **Soil softens when shaken hard.** At several stations the ringing frequencies fell in the later
  part of the record. The solver here is linear.
- **The source was not a point.** The rupture ran towards Antakya, and broke in more than one
  burst. That alone can change what two nearby places receive.
- **Buildings are not one frequency each,** and collapse depends on how they were designed and
  built. Ground motion at several stations exceeded what the code assumes for a 475-year return
  period. That explains part of the damage, not all of it.

So the honest answer is narrower than "soft ground did it": layers can multiply shaking at the
frequencies of ordinary buildings, the measurements show very large and very uneven shaking, and
explaining the unevenness needs drilled profiles and a model in two or three dimensions.

## Where this comes from

- Z. Gülerce, A. Askan and others, "Preliminary analysis of strong ground motion
  characteristics", chapter 4 of the METU Earthquake Engineering Research Center's reconnaissance
  report, February 2023. Accelerations, distances, Vs30 and HVSR peaks are from it. They were
  preliminary, and AFAD was still revising its records.

## Exercises

1. What depth of 200 m/s soil rings at 2 Hz?
2. A 0.3 s building stands on ground with $f_0 = 1$ Hz. Can the ground still amplify it? Look at
   the second peak.
3. Why can two stations with the same Vs30 ring at different frequencies?
