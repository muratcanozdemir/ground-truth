export default async function ({ assert, set, read, run }) {
  assert((await read("slip", 1)) > 4);
  await run(`(() => { const s = document.querySelector('select[data-name="stretch"]'); s.selectedIndex = 2; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("magnitude", 1)) > 7);
}
