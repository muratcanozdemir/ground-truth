export default async function ({ assert, set, read }) {
  assert((await read("quakes", 0)) >= 3, "the 2023 earthquakes are on the map");
  const f = await read("ringing", 1);
  assert(f > 2.2 && f < 2.6, `rings at ${f} Hz`);
  await set('input[data-name="depth"]', 100);
  assert((await read("ringing", 1)) < f / 2, "deeper ground rings lower");
  await set('input[data-name="depth"]', 36);
}
