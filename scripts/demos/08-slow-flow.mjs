export default async function ({ assert, shoot, click, set, read }) {
  const left = await read("left");
  assert(Math.abs(left - 900 / 2500) < 0.01, `what flowed should stay: ${left}`);
  await click('.creep-demo button[data-scene="mantle"]');
  assert((await read("left")) > 3.9);
  await shoot("08-creep", ".creep-demo");

  // Blankenbach 1a, as the page computes it.
  await click(".convect-demo button.finish");
  const [nu, speed] = [await read("nusselt", 1), await read("speed", 1)];
  assert(Math.abs(nu - 4.884) < 0.05 && Math.abs(speed - 42.86) < 0.5, `Nu ${nu}, speed ${speed}`);
  await shoot("08-convect", ".convect-demo");
  await set('.convect-demo input[data-name="rayleigh"]', 2.7);
  await click(".convect-demo button.finish");
  assert((await read("nusselt", 1)) < 1.05, "below the threshold it should only conduct");
}
