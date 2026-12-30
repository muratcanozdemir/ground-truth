export default async function ({ assert, set, read, run }) {
  const one = await read("front", 2);
  assert(one > 0);
  await set('.pressure-demo input[data-name="years"]', 4);
  assert(Math.abs((await read("front", 2)) / one - 2) < 0.01, "square root of time");
}
