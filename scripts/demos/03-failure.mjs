export default async function ({ assert, run, shoot, click, set, read }) {
  // Stretched to failure, the wall's sand slips at 45 + φ/2.
  await set('.push-demo input[data-name="squeeze"]', -1);
  assert(Math.abs((await read("dip")) - 61) < 1e-9);
  await shoot("03-active", ".push-demo");
  await click('.push-demo button[data-scene="crust"]');
  await set('.push-demo input[data-name="squeeze"]', 1);
  assert(Math.abs((await read("dip")) - 27.5) < 1e-9);
  assert((await read("ratio")) > 3, "squeezed ground bears several times the vertical stress");
  await shoot("03-thrust", ".push-demo");

  // The published benchmark, as the page loads it.
  const cutting = await read("safety", 1);
  assert(Math.abs(cutting - 0.987) < 0.01, `ACADS 1(a) gave ${cutting}`);
  await shoot("03-cutting", ".slope-demo");
  await set('.slope-demo input[data-name="height"]', 0.9);
  assert((await read("safety", 1)) > 1, "a little lower, it should stand");
  // Without cohesion, tan φ / tan β at any height.
  await set('.slope-demo input[data-name="cohesion"]', 2.9);
  const skin = Math.tan((19.6 * Math.PI) / 180) / Math.tan((26.6 * Math.PI) / 180);
  for (const height of [0.9, 2]) {
    await set('.slope-demo input[data-name="height"]', height);
    assert(Math.abs((await read("safety", 1)) - skin) < 0.02 * skin, "no cohesion, no size");
  }
  assert((await run(`document.querySelector('.slope-demo input[data-name="cohesion"] + output').value`)) === "0 Pa");
  await set('.slope-demo input[data-name="cohesion"]', Math.log10(3e3));
  await set('.slope-demo input[data-name="height"]', 2);
  assert((await read("safety", 1)) < 0.9 * cutting, "a higher slope should be less safe");
  await click('.slope-demo button[data-preset="mountain"]');
  assert((await read("safety", 1)) > 0);
  await shoot("03-mountain", ".slope-demo");
}
