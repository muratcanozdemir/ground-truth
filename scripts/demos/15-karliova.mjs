export default async function ({ assert, set, read, run }) {
  const quiet = await read("slip", 1);
  assert(quiet > 2.5 && quiet < 3.3, `${quiet} m owed`);
  await run(`(() => { const s = document.querySelector('select[data-name="stretch"]'); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("slip", 1)) < quiet / 2);
}
