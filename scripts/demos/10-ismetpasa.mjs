export default async function ({ assert, set, read }) {
  // The map comes first on the page, the column of patches second.
  assert((await read("quakes", 0)) >= 5, "the map shows the sequence");
  const rate = await read("rate", 1);
  assert(rate > 4 && rate < 12, `creep ${rate} mm a year`);
  assert((await read("surface", 1)) < 0.2, "a strengthening top should not break in the earthquake");
  await set('input[data-name="excess"]', -0.002);
  assert((await read("surface", 1)) > 1, "a weakening top should break");
  await set('input[data-name="excess"]', 0.01);
}
