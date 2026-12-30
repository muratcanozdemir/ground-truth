export default async function ({ assert, shoot, click, set, read }) {
  const panel = await read("wavelength");
  assert(panel > 0.05 && panel < 0.1, `panel wrinkles ${panel} m apart`);
  assert((await read("height")) > 0, "the default squeeze is past critical");
  await shoot("06-panel", ".fold-demo");
  await set('input[data-name="strain"]', 0);
  assert((await read("height")) === 0);
  await click('button[data-scene="rock"]');
  const rock = await read("wavelength");
  assert(Math.abs(rock - 2 * Math.PI * Math.cbrt(10 ** 2.3 / 6)) < 0.01, `rock folds ${rock} m apart`);
  assert((await read("height")) > 0.5, "the folds should show");
  await shoot("06-rock", ".fold-demo");
}
