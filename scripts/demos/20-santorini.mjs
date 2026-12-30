export default async function ({ assert, set, read, run }) {
  assert((await read("high", 1)) > 0.05 && (await read("low", 1)) > -0.01, "a dike raises both sides");
  await run(`(() => { const s = document.querySelector('.dip-demo select'); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("low", 1)) < -1);
}
