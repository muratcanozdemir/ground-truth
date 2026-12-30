export default async function ({ assert, set, read, run }) {
  assert((await read("speed", 1)) > 3400, "weak fault: supershear");
  await set('input[data-name="excess"]', 2.5);
  assert((await read("speed", 1)) < 3400, "strong fault: slower");
}
