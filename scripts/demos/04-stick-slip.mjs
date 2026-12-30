export default async function ({ assert, shoot, click, set, read }) {
  const joint = await read("events");
  assert(joint >= 4, `${joint} slips`);
  const first = await read("interval");
  await click('button[data-scene="fault"]');
  const years = (await read("interval")) / 3.156e7;
  const fault = await read("events");
  assert(fault >= 3 && fault <= joint && years > 20 && years < 200, `${fault} slips, ${years} years apart`);
  await shoot("04-fault");
  await click('button[data-scene="joint"]');
  assert((await read("interval")) === first);
  await set('input[data-name="excess"]', -0.0025);
  assert((await read("events")) === 0, "velocity strengthening should creep");
  await set('input[data-name="excess"]', 0.0045);
  await set('input[data-name="stiffness"]', 1.6);
  assert((await read("events")) === 0, "a stiff spring should creep");
}
