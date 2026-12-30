export default async function ({ assert, shoot, click, set, read }) {
  const flat = await read("slope");
  await click(".sand-demo button.finish");
  assert((await read("wall")) >= 60);
  const wedge = await read("slope");
  assert(wedge > flat + 2, `no wedge: ${flat}°, then ${wedge}°`);
  await shoot("07-sand", ".sand-demo");

  const dry = await read("slope", 1);
  await click('.taper-demo input[data-name="cover"]');
  await set('.taper-demo input[data-name="friction"]', 30);
  assert(Math.abs((await read("slope", 1)) - dry) < 1e-6, "hydrostatic water changes nothing");
  await click('.taper-demo input[data-name="cover"]');
  await set('.taper-demo input[data-name="pore"]', 0.9);
  const wet = await read("slope", 1);
  assert(Math.abs(dry - 6.2) < 0.1 && Math.abs(wet - 1.5) < 0.05, `taper ${dry}°, then ${wet}°`);

  await click('.taper-demo button[data-preset="taiwan"]');
  const taiwan = await read("slope", 1);
  assert(taiwan > 2 && taiwan < 4, `Taiwan at ${taiwan}°`);
  await shoot("07-taiwan", ".taper-demo");
  await set('.taper-demo input[data-name="base"]', 0);
  await set('.taper-demo input[data-name="dip"]', 0);
  assert(Math.abs(await read("slope", 1)) < 1e-6, "a frictionless base holds no taper");
}
