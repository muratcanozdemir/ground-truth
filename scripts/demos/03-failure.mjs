export default async function ({ assert, shoot, click, set, read }) {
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
  await set('.slope-demo input[data-name="height"]', 2);
  assert((await read("safety", 1)) < 0.9 * cutting, "a higher slope should be less safe");
  await click('.slope-demo button[data-preset="mountain"]');
  assert((await read("safety", 1)) > 0);
  await shoot("03-mountain", ".slope-demo");
}
