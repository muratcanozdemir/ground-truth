export default async function ({ assert, set, read }) {
  assert((await read("next")) > 0, "1942's stretch was loaded by 1939");
  for (const n of [2, 3, 4, 5, 6, 7]) {
    await set('input[data-name="count"]', n);
    assert((await read("next")) > 0, `after ${n}`);
  }
}
