export default async function ({ assert, set, read, run }) {
  const splay = await read("high", 1);
  assert(splay > 5 && splay < 20, `${splay} m`);
  await run(`(() => { const s = document.querySelector('.dip-demo select'); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  assert((await read("high", 1)) < splay);
}
