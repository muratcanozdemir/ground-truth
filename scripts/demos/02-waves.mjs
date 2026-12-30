export default async function ({ assert, run, until, shoot, click, set, read }) {
  const f0 = await read("f0");
  assert(Math.abs(f0 - 200 / 120) < 1e-9, `f0 is ${f0}`);
  // At resonance without damping, a uniform layer amplifies by one over the impedance ratio.
  await set('.column-demo input[data-name="damping"]', 0);
  await set('.column-demo input[data-name="frequency"]', 1);
  const peak = await read("amplification");
  assert(Math.abs(peak - 5) < 1e-9, `the peak is ${peak}`);
  await click('.column-demo button[data-scene="basin"]');
  assert(Math.abs((await read("amplification")) - peak) < 1e-9, "the basin should amplify alike");
  await shoot("02-basin", ".column-demo");

  await click(".field-demo button.finish");
  await until("the pulse to finish", async () => (await read("time", 1)) >= 420);
  const soft = await read("middle", 1);
  await shoot("02-field", ".field-demo");
  // With no soft ground, the middle of the surface shakes less.
  await set('.field-demo input[data-name="speed"]', 1);
  await click(".field-demo button.finish");
  const hard = await read("middle", 1);
  assert(soft > 1.2 * hard, `soft ${soft}, hard ${hard}`);
  assert.equal(await run(`document.querySelectorAll(".field-demo canvas").length`), 2);
}
