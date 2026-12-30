export default async function ({ assert, shoot, click, set, read }) {
  // Terzaghi: half settled near Tv = 0.197.
  await set('.clay-demo input[data-name="time"]', 80);
  const [settled, seconds] = [await read("settled"), await read("seconds")];
  assert(settled > 0.5 && settled < 0.9, `settled ${settled}`);
  await shoot("05-clay", ".clay-demo");
  await click('.clay-demo button[data-scene="basin"]');
  assert((await read("settled")) === settled, "the same share at the same Tv");
  assert(Math.abs((await read("seconds")) / seconds - 1e4) < 1, "a hundred times thicker, ten thousand times later");

  const slip = await read("slip", 1);
  assert(slip > 0, "the default seam should slip");
  await click('.well-demo button[data-scene="fault"]');
  const years = (await read("slip", 1)) / 3.156e7;
  assert(years > 0.05 && years < 50, `${years} years`);
  await set('.well-demo input[data-name="time"]', 120);
  assert((await read("used", 1)) > 1);
  await shoot("05-fault", ".well-demo");
}
