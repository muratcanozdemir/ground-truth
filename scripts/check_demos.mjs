// Drives the demo of the built book in headless Chrome, with no packages to install.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const book = fileURLToPath(new URL("../book", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
const server = createServer((request, response) => {
  const path = join(book, normalize(decodeURIComponent(new URL(request.url, "http://x").pathname)));
  try {
    const body = readFileSync(path);
    response.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));

const profile = mkdtempSync(join(tmpdir(), "ground-truth-chrome-"));
const chrome = spawn(
  process.env.CHROME ?? "google-chrome",
  ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--mute-audio", "--force-device-scale-factor=1",
    "--no-first-run", "--window-size=1200,2000", "about:blank"],
  // Its own process group, so that its helper processes can be stopped with it. Chrome leaves
  // files in the temporary directory, so give it the profile, which is removed afterwards.
  { stdio: "ignore", detached: true, env: { ...process.env, TMPDIR: profile } },
);
const exited = new Promise((done) => chrome.on("exit", done));

async function until(what, check, timeout = 30000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const value = await check();
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`timed out waiting for ${what}`);
}

let socket;
try {
  const portFile = join(profile, "DevToolsActivePort");
  const port = await until("Chrome", () => existsSync(portFile) && readFileSync(portFile, "utf8").split("\n")[0]);
  const target = await until("a tab", async () =>
    (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === "page"),
  );
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => Object.assign(socket, { onopen: done, onerror: fail }));

  let id = 0;
  const pending = new Map();
  const errors = [];
  const requested = [];
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) pending.get(message.id)(message);
    else if (message.method === "Network.requestWillBeSent") requested.push(message.params.request.url);
    else if (message.method === "Runtime.exceptionThrown") errors.push(message.params.exceptionDetails);
    else if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error")
      errors.push(message.params.args);
  };
  const call = async (method, params = {}) => {
    const reply = await new Promise((done) => {
      pending.set(++id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
    assert(!reply.error, `${method}: ${reply.error?.message}`);
    return reply.result;
  };
  const run = async (expression) =>
    (await call("Runtime.evaluate", { expression, returnByValue: true, userGesture: true })).result.value;
  await call("Runtime.enable");
  await call("Network.enable");
  const shots = process.argv[2];
  const origin = `http://127.0.0.1:${server.address().port}`;
  const save = async (name, params = {}) => {
    if (!shots) return;
    const { data } = await call("Page.captureScreenshot", params);
    writeFileSync(join(shots, `${name}.png`), Buffer.from(data, "base64"));
  };
  /** A picture of one element. */
  const shoot = async (name, selector = ".demo") => {
    const clip = await run(`(() => {
      const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
      return { x: r.x + scrollX, y: r.y + scrollY, width: r.width, height: r.height, scale: 1 };
    })()`);
    await save(name, { clip, captureBeyondViewport: true });
  };
  const set = (selector, value) => run(`(() => {
    const e = document.querySelector(${JSON.stringify(selector)});
    e.value = ${JSON.stringify(String(value))};
    e.dispatchEvent(new Event("input"));
    e.dispatchEvent(new Event("change"));
  })()`);
  const click = (selector) => run(`document.querySelector(${JSON.stringify(selector)}).click()`);
  const read = async (key, i = 0) => Number(await run(`document.querySelectorAll(".demo")[${i}].dataset.${key}`));
  const ready = () => run(`document.readyState === "complete" &&
    [...document.querySelectorAll(".demo")].every((d) => d.dataset.ready === "true")`);
  const context = { assert, call, run, sleep, until, shoot, set, click, read };

  const summary = readFileSync(new URL("../doc/SUMMARY.md", import.meta.url), "utf8");
  const pages = [...summary.matchAll(/^(?:- )?\[.*?\]\((.+?)\.md\)/gm)].map((m) => m[1]);
  const only = process.argv[3];
  for (const page of pages.filter((p) => !only || p === only)) {
    await call("Emulation.clearDeviceMetricsOverride");
    await call("Page.navigate", { url: `${origin}/${page}.html` });
    await until(page, async () => (await run(`location.pathname === "/${page}.html"`)) && ready());
    const demos = await run(`document.querySelectorAll(".demo").length`);
    assert(!(await run(`/\\\\[(\\[]|\\$|katex-error/.test(document.querySelector("main").innerHTML)`)),
      `${page}: an equation did not render`);
    for (let i = 0; i < demos; i++) await shoot(`${page}-${i}`, `.demo:nth-of-type(${i + 1}), .demo`);
    const script = new URL(`demos/${page}.mjs`, import.meta.url);
    assert(!demos || existsSync(script), `${page} has a demo and no check`);
    if (demos) await (await import(script)).default(context);

    // On a phone, nothing may stick out sideways.
    await call("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 1, mobile: true });
    await call("Page.reload");
    await sleep(500);
    await until(`${page} on a phone`, ready);
    assert(await run(`document.documentElement.scrollWidth <= 390`), `${page} scrolls sideways on a phone`);
    if (demos) await run(`document.querySelector(".demo").scrollIntoView()`);
    await save(`${page}-phone`);
    console.log(`${page}: ${demos} demo(s) work.`);
  }
  const stale = requested.filter((url) => /\/demo\/[^?]+$/.test(url) && !url.includes("?"));
  assert.deepEqual(stale, [], "fetched without a version");
  assert.equal(errors.length, 0, JSON.stringify(errors));
} catch (error) {
  throw error;
} finally {
  socket?.close();
  process.kill(-chrome.pid);
  await exited;
  // Helpers outlive the main process for a moment, and write to the profile while they do.
  await until("Chrome's helpers to stop", () => {
    try {
      process.kill(-chrome.pid, 0);
      return false;
    } catch {
      return true;
    }
  });
  server.close();
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
