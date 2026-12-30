export default async function ({ assert, set, read, run }) {
  const buried = await read("high", 1);
  assert(buried > 0.3, `${buried}`);
  assert((await read("magnitude", 2)) > 6.8);
}
