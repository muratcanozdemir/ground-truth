export default async function ({ assert, set, read, run }) {
  const slip = await read("slip", 1);
  assert(slip > 4 && slip < 6, `${slip} m owed`);
  assert((await read("magnitude", 1)) > 7);
  await set('input[data-name="locked"]', 0.5);
  assert((await read("slip", 1)) < slip);
}
