export default async function ({ assert, read, until, run }) {
  assert((await read("quakes")) > 5);
  assert(await run(`document.querySelectorAll(".map-demo .fault").length > 200`), "no faults drawn");
  await run(`document.querySelector(".map-demo .quake.on").dispatchEvent(new Event("pointerenter"))`);
  await until("a reading", () => run(`document.querySelector(".map-demo .said").textContent.includes("magnitude")`));
}
