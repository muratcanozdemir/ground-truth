export default async function ({ assert, set, read }) {
  const f = await read("ringing", 1);
  assert(f > 0.67 && f < 1.25, `rings at ${f} Hz`);
  const first = await read("first", 2);
  assert(first > 180 && first < 900, `arrives after ${first} s`);
  assert((await read("high", 2)) > 0.3);
  await set('input[data-name="deep"]', 900);
  assert((await read("first", 2)) < first, "deeper water is faster");
  await set('input[data-name="deep"]', 500);
}
