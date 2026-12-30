export default async function ({ assert, set, read, run }) {
  assert((await read("high", 1)) > 0.3 && (await read("low", 1)) < -0.1);
  assert((await read("magnitude", 2)) > 8);
}
