// Offline frame capture for the Three.js title/outro.
//
// Serves the repo over HTTP, drives headless Edge over the DevTools protocol
// (no puppeteer needed) and calls window.__renderAt(t) for every frame.
//
//   node capture.mjs --shot intro --out ../_frames_web
//   node capture.mjs --shot outro --out ../_frames_web
//   node capture.mjs --shot intro --times 0.5,1.5,3,5,6.8 --out ../_stills_web
//
// Each full shot is 210 frames at 30 fps (7.0 s): intro/####.png or outro/####.png.
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { spawn, execFileSync } from "node:child_process";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "../../..");

const args = process.argv.slice(2);
const opt = (name, def = null) => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && i + 1 < args.length ? args[i + 1] : def;
};
const flag = (name) => args.includes(`--${name}`);

const shot = opt("shot", "intro");
const fps = Number(opt("fps", "30"));
const width = Number(opt("width", "1280"));
const height = Number(opt("height", "720"));
const count = Number(opt("count", String(Math.round(7.0 * fps))));
const timesArg = opt("times", null);
const outDir = path.resolve(HERE, opt("out", "../_frames_web"));
const swiftshader = flag("swiftshader");
const edgePath = opt("edge", "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe");

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".glb": "model/gltf-binary",
  ".gltf": "model/gltf+json",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
  ".hdr": "application/octet-stream",
  ".bin": "application/octet-stream",
};

function startServer() {
  return new Promise((resolve) => {
    const srv = http.createServer((req, res) => {
      try {
        const u = new URL(req.url, "http://127.0.0.1");
        let rel = decodeURIComponent(u.pathname);
        if (rel === "/") rel = "/examples/lilith/web/index.html";
        const file = path.normalize(path.join(ROOT, rel));
        if (!file.startsWith(ROOT) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
          res.writeHead(404);
          res.end("not found");
          return;
        }
        res.writeHead(200, {
          "Content-Type": MIME[path.extname(file).toLowerCase()] || "application/octet-stream",
          "Cache-Control": "no-store",
        });
        fs.createReadStream(file).pipe(res);
      } catch (e) {
        res.writeHead(500);
        res.end(String(e));
      }
    });
    srv.listen(0, "127.0.0.1", () => resolve({ srv, port: srv.address().port }));
  });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function getPageTarget(debugPort, timeoutMs = 20000) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    try {
      const r = await fetch(`http://127.0.0.1:${debugPort}/json/list`);
      const list = await r.json();
      const pages = list.filter((x) => x.type === "page" && x.webSocketDebuggerUrl);
      if (pages.length) return pages[0].webSocketDebuggerUrl;
    } catch {}
    await sleep(150);
  }
  throw new Error("Edge DevTools endpoint did not come up");
}

function connect(wsUrl) {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(wsUrl);
    let nextId = 1;
    const pending = new Map();
    const listeners = new Map();
    ws.addEventListener("open", () => resolve({ send, on, close: () => ws.close() }));
    ws.addEventListener("error", (e) => reject(new Error("CDP socket error: " + (e.message || e))));
    ws.addEventListener("message", (ev) => {
      const msg = JSON.parse(typeof ev.data === "string" ? ev.data : Buffer.from(ev.data).toString("utf8"));
      if (msg.id && pending.has(msg.id)) {
        const { res, rej } = pending.get(msg.id);
        pending.delete(msg.id);
        if (msg.error) rej(new Error(`${msg.error.message} (${JSON.stringify(msg.error.data || "")})`));
        else res(msg.result);
      } else if (msg.method) {
        const ls = listeners.get(msg.method) || [];
        for (const fn of ls) fn(msg.params);
      }
    });
    function send(method, params = {}) {
      return new Promise((res, rej) => {
        const id = nextId++;
        pending.set(id, { res, rej });
        ws.send(JSON.stringify({ id, method, params }));
      });
    }
    function on(method, fn) {
      if (!listeners.has(method)) listeners.set(method, []);
      listeners.get(method).push(fn);
    }
  });
}

async function launchAndCapture() {
  const { srv, port } = await startServer();
  const debugPort = 9400 + Math.floor(Math.random() * 400);
  const profile = fs.mkdtempSync(path.join(process.env.TEMP || process.env.TMP || ".", "lilith-edge-"));
  const flags = [
    "--headless=new",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-sync",
    "--disable-extensions",
    "--disable-features=msEdgeFirstRunExperience,Translate,msEdgeSidebarV2",
    "--hide-scrollbars",
    "--mute-audio",
    "--force-device-scale-factor=1",
    `--window-size=${width},${height}`,
    `--remote-debugging-port=${debugPort}`,
    `--user-data-dir=${profile}`,
    "about:blank",
  ];
  if (swiftshader) {
    flags.unshift("--enable-unsafe-swiftshader", "--ignore-gpu-blocklist", "--use-angle=swiftshader");
  } else {
    flags.unshift("--ignore-gpu-blocklist");
  }
  const edge = spawn(edgePath, flags, { stdio: ["ignore", "ignore", "pipe"] });
  let edgeErr = "";
  edge.stderr.on("data", (d) => { edgeErr += d.toString(); });

  let cdp = null;
  const cleanup = () => {
    try { cdp && cdp.close(); } catch {}
    try { srv.close(); } catch {}
    try { execFileSync("taskkill", ["/pid", String(edge.pid), "/T", "/F"], { stdio: "ignore" }); } catch {}
    try { fs.rmSync(profile, { recursive: true, force: true }); } catch {}
  };

  try {
    const wsUrl = await getPageTarget(debugPort);
    cdp = await connect(wsUrl);
    const { send, on } = cdp;
    await send("Page.enable");
    await send("Runtime.enable");
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });

    const url = `http://127.0.0.1:${port}/examples/lilith/web/index.html?shot=${shot}&capture=1`;
    const loaded = new Promise((res) => on("Page.loadEventFired", res));
    await send("Page.navigate", { url });
    await Promise.race([loaded, sleep(15000)]);

    const evalJs = async (expression) => {
      const r = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (r.exceptionDetails) {
        throw new Error("page error: " + (r.exceptionDetails.exception?.description || r.exceptionDetails.text));
      }
      return r.result ? r.result.value : undefined;
    };

    // wait for the GLB + scene
    const t0 = Date.now();
    for (;;) {
      const state = await evalJs("({ready: !!window.__ready, error: window.__error || null})");
      if (state.error) throw new Error("scene failed to load: " + state.error);
      if (state.ready) break;
      if (Date.now() - t0 > 60000) throw new Error("timed out waiting for window.__ready");
      await sleep(120);
    }
    const info = await evalJs("window.__info()");
    console.log(`[capture] ${shot}: ${width}x${height} @ ${fps} fps, webgl=${info.gl}, tris=${info.tris}`);

    const snap = async (file) => {
      const r = await send("Page.captureScreenshot", { format: "png", fromSurface: true, captureBeyondViewport: false });
      fs.writeFileSync(file, Buffer.from(r.data, "base64"));
    };

    if (shot === "viewer") {
      fs.mkdirSync(outDir, { recursive: true });
      await sleep(1200);
      const file = path.join(outDir, "viewer.png");
      await snap(file);
      console.log(`[capture] viewer -> ${file}`);
    } else if (timesArg) {
      fs.mkdirSync(outDir, { recursive: true });
      for (const ts of timesArg.split(",")) {
        const t = Number(ts);
        await evalJs(`window.__renderAt(${t})`);
        const file = path.join(outDir, `still_${shot}_${t.toFixed(2).padStart(5, "0")}.png`);
        await snap(file);
        console.log(`[capture] still t=${t.toFixed(2)} -> ${file}`);
      }
    } else if (timesArg === null) {
      const dir = path.join(outDir, shot);
      fs.mkdirSync(dir, { recursive: true });
      const start = Date.now();
      for (let i = 0; i < count; i++) {
        const t = i / fps;
        await evalJs(`window.__renderAt(${t.toFixed(5)})`);
        const file = path.join(dir, `${String(i).padStart(4, "0")}.png`);
        await snap(file);
        if (i % 30 === 0 || i === count - 1) {
          const el = (Date.now() - start) / 1000;
          console.log(`[capture] ${shot} frame ${i + 1}/${count}  t=${t.toFixed(2)}s  (${el.toFixed(1)}s elapsed)`);
        }
      }
      console.log(`[capture] wrote ${count} ${shot} frames to ${dir}`);
    }
  } catch (e) {
    console.error("[capture] FAILED:", e.message);
    if (edgeErr) console.error(edgeErr.split("\n").slice(-8).join("\n"));
    process.exitCode = 1;
  } finally {
    cleanup();
  }
}

launchAndCapture().then(() => process.exit(process.exitCode || 0));
