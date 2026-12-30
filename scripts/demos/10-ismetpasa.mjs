export default async function ({ assert, set, read }) {
  const rate = await read("rate");
  assert(rate > 4 && rate < 12, `creep ${rate} mm a year`);
  assert((await read("surface")) < 0.2, "a strengthening top should not break in the earthquake");
  await set('input[data-name="excess"]', -0.002);
  assert((await read("surface")) > 1, "a weakening top should break");
  await set('input[data-name="excess"]', 0.01);
}
