export default async function ({ assert, set, read, run }) {
  assert((await read("front", 1)) > 1);
}
