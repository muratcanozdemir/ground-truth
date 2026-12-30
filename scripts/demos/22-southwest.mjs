export default async function ({ assert, set, read, run }) {
  const burdur = -(await read("low", 1));
  assert(burdur > 1.2 && burdur < 1.8, `${burdur} m`);
  await run(`(() => { const s = document.querySelector('.dip-demo select'); s.selectedIndex = 1; s.dispatchEvent(new Event("change")); })()`);
  const dinar = -(await read("low", 1));
  assert(dinar > 0.2 && dinar < 0.45, `${dinar} m`);
}
