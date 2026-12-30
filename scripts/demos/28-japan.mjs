export default async function ({ assert, set, read, run }) {
  assert((await read("high", 1)) > 3 && (await read("low", 1)) < -0.3);
}
