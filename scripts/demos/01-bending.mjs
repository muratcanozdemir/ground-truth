export default async function ({ assert, call, run, shoot, click, set, read }) {
  const slab = { alpha: await read("alpha"), sag: await read("sag") };
  assert(Math.abs(slab.alpha - 2.39) < 0.01, `slab α is ${slab.alpha}`);

  // The point of the chapter: another scale, the same shape.
  await click('button[data-scene="ocean"]');
  const ocean = { alpha: await read("alpha"), sag: await read("sag") };
  assert(Math.abs(ocean.alpha - 103e3) < 1e3, `ocean α is ${ocean.alpha}`);
  assert(Math.abs(ocean.sag - slab.sag) < 1e-9, `the shape changed: ${slab.sag}, then ${ocean.sag}`);
  await shoot("01-ocean");

  await click("button.edge");
  assert((await read("sag")) > 1.5 * ocean.sag, "a load at the edge should sag further");
  await shoot("01-edge");

  // Dragging moves the load, here to the middle.
  const at = await run(`(() => {
    const c = document.querySelector("canvas.section");
    c.scrollIntoView({ block: "center" });
    const { left, top, width, height } = c.getBoundingClientRect();
    return { x: left + width / 2, y: top + height / 2, button: "left", clickCount: 1 };
  })()`);
  await call("Input.dispatchMouseEvent", { type: "mousePressed", ...at });
  await call("Input.dispatchMouseEvent", { type: "mouseReleased", ...at });
  assert(Math.abs((await read("sag")) - ocean.sag) < 1e-3, "dragging to the middle did not move the load back");

  // Each scale remembers its own materials.
  await set('input[data-material="thickness"]', 20);
  const thin = await read("alpha");
  assert(thin < ocean.alpha);
  await click('button[data-scene="slab"]');
  await click('button[data-scene="ocean"]');
  assert.equal(await read("alpha"), thin);
}
