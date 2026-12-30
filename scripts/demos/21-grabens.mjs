export default async function ({ assert, set, read, run }) {
  const graben = await read("low", 1);
  assert(graben < -0.5, `${graben} m`);
  await run(`(() => { const s = document.querySelector('.dip-demo select'); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("low", 1)) < -0.5, "one fault also drops its hanging side");
}
