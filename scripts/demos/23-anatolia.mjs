export default async function ({ assert, set, read, run }) {
  const rigid = await read("misfit");
  assert(rigid < 2, `${rigid}`);
  await run(`(() => { const s = document.querySelector('.blocks-demo select'); s.selectedIndex = 4; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("misfit")) > 2 * rigid);
}
