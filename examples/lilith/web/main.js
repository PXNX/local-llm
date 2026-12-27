// LILITH - Three.js title (0-7 s) and outro (113-120 s) on the same night
// apartment exported from Blender (../lilith.glb), plus an interactive viewer.
//
//   index.html                     interactive OrbitControls viewer
//   index.html?shot=intro&capture=1   deterministic frames via window.__renderAt(t)
//   index.html?shot=outro&capture=1
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

const params = new URLSearchParams(location.search);
const shot = params.get("shot") || "viewer"; // viewer | intro | outro
const capture = params.has("capture");
const DURATION = { intro: 7.0, outro: 7.0, viewer: 0 };

const $ = (id) => document.getElementById(id);
const clamp01 = (x) => Math.min(1, Math.max(0, x));
const smooth = (a, b, x) => {
  const t = clamp01((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const lerp = THREE.MathUtils.lerp;

const canvas = $("stage");
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance", preserveDrawingBuffer: capture });
renderer.setPixelRatio(capture ? 1 : Math.min(window.devicePixelRatio || 1, 2));
renderer.setSize(window.innerWidth, window.innerHeight, false);
renderer.outputColorSpace = THREE.SRGBColorSpace;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.1;
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
renderer.shadowMap.autoUpdate = false;

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x05070f);
const camera = new THREE.PerspectiveCamera(38, window.innerWidth / window.innerHeight, 0.04, 80);

// ------------------------------------------------------------------ lights
// The GLB carries its day-time Blender lights; we turn those off and light
// the room for the night scene the film ends on.
const hemi = new THREE.HemisphereLight(0x2e3f70, 0x3a2718, 0.42);
scene.add(hemi);
scene.add(new THREE.AmbientLight(0x2b3554, 0.3));

const moonLight = new THREE.DirectionalLight(0x9fb8ff, 1.3);
moonLight.position.set(0.3, 4.05, -5.5);
moonLight.target.position.set(0.0, 0.2, 0.35);
moonLight.castShadow = true;
moonLight.shadow.mapSize.set(2048, 2048);
moonLight.shadow.camera.left = -6.5;
moonLight.shadow.camera.right = 6.5;
moonLight.shadow.camera.top = 6.5;
moonLight.shadow.camera.bottom = -5.5;
moonLight.shadow.camera.near = 0.5;
moonLight.shadow.camera.far = 18;
moonLight.shadow.bias = -0.0008;
moonLight.shadow.normalBias = 0.025;
moonLight.shadow.radius = 3;
scene.add(moonLight, moonLight.target);

const lampLight = new THREE.PointLight(0xffc48c, 54, 18, 2);
lampLight.position.set(-3.5, 2.2, 1.2);
scene.add(lampLight);

const lampBounce = new THREE.PointLight(0xffcf9a, 12, 12, 2);
lampBounce.position.set(-0.9, 1.35, 1.25);
scene.add(lampBounce);

const windowFill = new THREE.PointLight(0x8aa6ff, 6.5, 12, 2);
windowFill.position.set(0.0, 2.35, -2.5);
scene.add(windowFill);

const catKicker = new THREE.PointLight(0xffdcb0, 9, 9, 2);
catKicker.position.set(1.35, 1.15, 0.1);
scene.add(catKicker);

// soft warm fill that rides with the camera so Lilith reads in every shot
scene.add(camera);
const camFill = new THREE.PointLight(0xffe1bb, 4.2, 14, 1);
camera.add(camFill);

// ------------------------------------------------------------------ sky / stars / glow / dust
const skyGroup = new THREE.Group();
scene.add(skyGroup);

function discTexture(inner, outer, stops) {
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d");
  const grd = g.createRadialGradient(128, 128, inner, 128, 128, outer);
  for (const [p, col] of stops) grd.addColorStop(p, col);
  g.fillStyle = grd;
  g.fillRect(0, 0, 256, 256);
  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

const glowTex = discTexture(0, 128, [
  [0.0, "rgba(255,250,235,0.92)"],
  [0.14, "rgba(205,222,255,0.42)"],
  [0.42, "rgba(125,160,255,0.13)"],
  [1.0, "rgba(60,90,200,0)"],
]);
const moonGlow = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTex, blending: THREE.AdditiveBlending, transparent: true, depthWrite: false, opacity: 0.95 }));
moonGlow.position.set(0.3, 3.38, -6.14);
moonGlow.scale.set(2.8, 2.8, 1);
skyGroup.add(moonGlow);

// Dark facade outside the window wall: the exported room has no outside,
// and the moonlight is a directional light that would otherwise flood a cream wall.
{
  const facadeMat = new THREE.MeshStandardMaterial({ color: 0x0c1322, roughness: 0.96, metalness: 0 });
  const panels = [
    [-4.81, 2.5, 8.38, 8.2], // left of the window
    [4.81, 2.5, 8.38, 8.2],  // right of the window
    [0, 4.7, 1.3, 3.0],      // above
    [0, 0.05, 1.3, 2.3],     // below
  ];
  for (const [x, y, w, h] of panels) {
    const m = new THREE.Mesh(new THREE.PlaneGeometry(w, h), facadeMat);
    m.position.set(x, y, -3.74);
    m.rotation.y = Math.PI;
    m.receiveShadow = true;
    scene.add(m);
  }
}

function starLayer(count, size, color, seed) {
  let s = seed >>> 0;
  const rnd = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
  const pos = new Float32Array(count * 3);
  for (let i = 0; i < count; i++) {
    pos[i * 3] = (rnd() * 2 - 1) * 4.2;
    pos[i * 3 + 1] = 0.5 + rnd() * 4.2;
    pos[i * 3 + 2] = -6.35 + rnd() * 0.55;
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  const mat = new THREE.PointsMaterial({ color, size, sizeAttenuation: true, transparent: true, opacity: 0.9, blending: THREE.AdditiveBlending, depthWrite: false });
  const pts = new THREE.Points(geo, mat);
  skyGroup.add(pts);
  return pts;
}
const starsA = starLayer(220, 0.032, 0xdce6ff, 7);
const starsB = starLayer(48, 0.058, 0xfff3dc, 91);

const dustGeo = new THREE.BufferGeometry();
{
  let s = 1234567;
  const rnd = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
  const n = 150;
  const pos = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    pos[i * 3] = -3.6 + rnd() * 5.4;
    pos[i * 3 + 1] = 0.15 + rnd() * 2.7;
    pos[i * 3 + 2] = -1.8 + rnd() * 4.2;
  }
  dustGeo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
}
const dust = new THREE.Points(dustGeo, new THREE.PointsMaterial({ color: 0xffd6a0, size: 0.014, sizeAttenuation: true, transparent: true, opacity: 0.5, blending: THREE.AdditiveBlending, depthWrite: false }));
scene.add(dust);

// ------------------------------------------------------------------ camera paths
const introPos = new THREE.CatmullRomCurve3([
  new THREE.Vector3(0.42, 2.42, -6.95),
  new THREE.Vector3(0.24, 2.32, -4.9),
  new THREE.Vector3(0.1, 2.08, -3.25),
  new THREE.Vector3(0.45, 1.62, -2.62),
  new THREE.Vector3(1.05, 1.18, -2.45),
], false, "centripetal");
const introLook = new THREE.CatmullRomCurve3([
  new THREE.Vector3(0.06, 2.0, 0.9),
  new THREE.Vector3(0.04, 1.55, 0.55),
  new THREE.Vector3(0.02, 0.95, 0.2),
  new THREE.Vector3(0.04, 0.68, 0.06),
], false, "centripetal");

const outroPos = new THREE.CatmullRomCurve3([
  new THREE.Vector3(0.62, 1.18, 3.25),
  new THREE.Vector3(0.58, 1.26, 3.62),
  new THREE.Vector3(0.52, 1.36, 4.02),
], false, "centripetal");
const outroLook = new THREE.CatmullRomCurve3([
  new THREE.Vector3(-1.02, 0.96, -0.1),
  new THREE.Vector3(-1.06, 1.04, -0.15),
  new THREE.Vector3(-1.12, 1.12, -0.2),
], false, "centripetal");

// ------------------------------------------------------------------ overlays
const veil = $("veil");
const introEl = $("intro");
const introH1 = introEl.querySelector("h1");
const introMark = introEl.querySelector(".mark");
const introRule = introEl.querySelector(".rule");
const outroEl = $("outro");
const outroH2 = outroEl.querySelector("h2");
const outroMark = outroEl.querySelector(".mark");
const creditEls = [...outroEl.querySelectorAll(".credit")];

function setIntroOverlay(t) {
  const a = smooth(0.75, 1.75, t);
  const b = smooth(4.35, 5.15, t);
  const op = a * (1 - b);
  introEl.style.opacity = op.toFixed(4);
  const settle = smooth(0.75, 3.2, t);
  const spacing = lerp(0.62, 0.34, settle);
  introH1.style.letterSpacing = spacing.toFixed(4) + "em";
  introH1.style.transform = `translateY(${lerp(14, 0, settle).toFixed(2)}px) scale(${lerp(1.035, 1, settle).toFixed(4)})`;
  const m = smooth(0.7, 1.7, t) * (1 - smooth(4.3, 5.1, t));
  introMark.style.opacity = m.toFixed(4);
  introMark.style.transform = `translateY(${lerp(10, 0, smooth(0.7, 2.6, t)).toFixed(2)}px) rotate(${(lerp(-18, 0, smooth(0.7, 3.2, t))).toFixed(2)}deg)`;
  const r = smooth(1.55, 2.55, t) * (1 - smooth(4.3, 5.1, t));
  introRule.style.opacity = r.toFixed(4);
}

function setOutroOverlay(t) {
  const out = 1 - smooth(6.35, 6.86, t);
  const titleIn = smooth(0.35, 1.25, t);
  outroEl.style.opacity = (titleIn * out).toFixed(4);
  const settle = smooth(0.35, 2.8, t);
  outroH2.style.transform = `translateY(${lerp(14, 0, settle).toFixed(2)}px) scale(${lerp(1.03, 1, settle).toFixed(4)})`;
  outroH2.style.letterSpacing = `${lerp(0.05, 0.02, settle).toFixed(4)}em`;
  outroMark.style.opacity = (smooth(0.25, 1.1, t) * out).toFixed(4);
  creditEls.forEach((el, i) => {
    const a = smooth(1.45 + i * 0.42, 2.05 + i * 0.42, t);
    el.style.opacity = (a * out).toFixed(4);
    el.style.transform = `translateY(${lerp(8, 0, a).toFixed(2)}px)`;
  });
}

function setVeilIntro(t) {
  const op = Math.max(1 - smooth(0.0, 0.95, t), smooth(6.7, 7.0, t));
  veil.style.opacity = op.toFixed(4);
}
function setVeilOutro(t) {
  const op = Math.max(1 - smooth(0.0, 0.55, t), smooth(6.62, 7.0, t));
  veil.style.opacity = op.toFixed(4);
}

// ------------------------------------------------------------------ scene
const rig = {
  root: null, body: null, head: null, tails: [], wingA: null, wingB: null, moth: null,
  mothBase: new THREE.Vector3(0.45, 1.7, -3.1),
  catRot: { intro: 1.16, outro: -1.25, viewer: -0.82 },
  ready: false,
};

function buildAtmosphere(gltf) {
  const root = gltf.scene;
  scene.add(root);

  root.traverse((o) => {
    if (o.isLight) {
      o.visible = false;
      o.intensity = 0;
      return;
    }
    if (o.isMesh) {
      o.castShadow = true;
      o.receiveShadow = true;
      const mats = Array.isArray(o.material) ? o.material : [o.material];
      for (const m of mats) {
        if (!m) continue;
        if (m.name === "NightSky") {
          m.emissive = new THREE.Color(0.03, 0.06, 0.16);
          m.emissiveIntensity = 1.0;
          m.fog = false;
        } else if (m.name === "Moon") {
          m.emissiveIntensity = 2.4;
        } else if (m.name === "Star") {
          m.emissiveIntensity = 2.2;
        } else if (m.name === "LilithGlint") {
          m.emissiveIntensity = 1.2;
        } else if (m.name === "MothWing") {
          m.emissiveIntensity = 0.9;
        } else if (m.name === "LilithFur" && "sheen" in m) {
          // Blender's KHR_materials_sheen export drops the sheen weight, so set it
          // back to the Blender value or the dark seal fur washes out to beige.
          m.sheen = 0.22;
          m.sheenRoughness = 0.6;
        }
        if (m.isMeshStandardMaterial) {
          m.envMapIntensity = 0.5;
        }
      }
    }
  });

  const helperWall = root.getObjectByName("WallBack");
  if (helperWall) helperWall.visible = false; // hide_render helper in the Blender scene

  rig.root = root.getObjectByName("LilithRoot");
  rig.body = root.getObjectByName("Body");
  rig.head = root.getObjectByName("Head");
  rig.tails = ["Tail1", "Tail2", "Tail3", "Tail4", "Tail5"].map((n) => root.getObjectByName(n)).filter(Boolean);
  rig.tail0 = root.getObjectByName("Tail0");
  rig.wingA = root.getObjectByName("WingPivot-1") || root.getObjectByName("WingPivot1");
  rig.wingB = root.getObjectByName("WingPivot1");
  rig.moth = root.getObjectByName("Moth");
  if (rig.moth) rig.mothBase.copy(rig.moth.position);

  const sky = root.getObjectByName("Sky");
  if (sky) skyGroup.add(sky); // keep sky/moon/stars switchable together
  const moonMesh = root.getObjectByName("Moon");
  if (moonMesh) {
    moonMesh.position.set(0.3, 3.38, -6.2);
    skyGroup.add(moonMesh);
  }
  for (const n of ["Star0", "Star1", "Star2", "Star3", "Star4"]) {
    const st = root.getObjectByName(n);
    if (st) skyGroup.add(st);
  }
  // Keep the sky objects in root's world transform (identity), just reparented.
}

// Idle life for the cat, moth and dust - a pure function of time so capture is deterministic.
function animateLife(t) {
  if (rig.body) {
    rig.body.position.y = 0.46 + 0.006 * Math.sin(t * 2.0);
  }
  if (rig.head) {
    rig.head.rotation.y = 0.10 * Math.sin(t * 0.55) + 0.03 * Math.sin(t * 1.7 + 0.4);
    rig.head.rotation.z = 0.035 * Math.sin(t * 0.8 + 1.2);
    rig.head.rotation.x = 0.02 * Math.sin(t * 1.1);
  }
  if (rig.tail0) rig.tail0.rotation.z = 0.0;
  rig.tails.forEach((seg, i) => {
    seg.rotation.y = (0.09 + i * 0.035) * Math.sin(t * 1.25 - i * 0.55);
    seg.rotation.z = 0.03 * Math.sin(t * 0.9 - i * 0.4);
  });
  if (rig.moth) {
    const b = rig.mothBase;
    rig.moth.position.set(
      b.x - 0.16 + 0.24 * Math.sin(t * 1.55 + 0.3),
      b.y + 0.16 + 0.2 * Math.sin(t * 2.35 + 1.0) + 0.05 * Math.sin(t * 7.0),
      b.z + 0.42 + 0.26 * Math.sin(t * 1.05 + 2.2)
    );
    rig.moth.rotation.set(0.15 * Math.sin(t * 2.1), 0.45 * Math.sin(t * 1.35 + 0.5), 0.1 * Math.sin(t * 1.8));
  }
  const flap = Math.sin(t * 36.0);
  if (rig.wingA) rig.wingA.rotation.y = flap * 0.85;
  if (rig.wingB) rig.wingB.rotation.y = -flap * 0.85;

  starsA.material.opacity = 0.72 + 0.2 * Math.sin(t * 1.7);
  starsB.material.opacity = 0.78 + 0.18 * Math.sin(t * 2.3 + 1.0);
  moonGlow.material.opacity = 0.88 + 0.06 * Math.sin(t * 0.9);
  dust.rotation.y = t * 0.025;
  dust.position.y = 0.05 * Math.sin(t * 0.35);
  lampLight.intensity = 54 + 2.0 * Math.sin(t * 5.1) + 1.1 * Math.sin(t * 8.3 + 1.0);
}

function applyShot(t) {
  camera.fov = 38;
  if (shot === "intro") {
    const raw = clamp01(t / DURATION.intro);
    const u = smooth(0.02, 0.93, raw);
    const p = introPos.getPointAt(u);
    const l = introLook.getPointAt(u);
    p.x += 0.012 * Math.sin(t * 0.9);
    p.y += 0.01 * Math.sin(t * 1.25 + 0.6);
    camera.position.copy(p);
    camera.lookAt(l);
    skyGroup.visible = camera.position.z > -3.45;
    if (rig.root) rig.root.rotation.y = rig.catRot.intro;
    setVeilIntro(t);
    setIntroOverlay(t);
    outroEl.style.opacity = "0";
  } else if (shot === "outro") {
    const raw = clamp01(t / DURATION.outro);
    const u = smooth(0.0, 1.0, raw);
    const p = outroPos.getPointAt(u);
    const l = outroLook.getPointAt(u);
    p.x += 0.012 * Math.sin(t * 0.8 + 0.5);
    p.y += 0.008 * Math.sin(t * 1.1);
    camera.fov = 42;
    camera.position.copy(p);
    camera.lookAt(l);
    skyGroup.visible = true;
    if (rig.root) rig.root.rotation.y = rig.catRot.outro;
    setVeilOutro(t);
    setOutroOverlay(t);
    introEl.style.opacity = "0";
  }
  camera.updateProjectionMatrix();
  animateLife(t);
}

let controls = null;
let clockStart = performance.now();
let viewerElapsed = 0;

function startViewer() {
  document.body.classList.add("viewer");
  camera.fov = 40;
  camera.position.set(1.95, 1.32, 2.75);
  camera.updateProjectionMatrix();
  controls = new OrbitControls(camera, canvas);
  controls.target.set(0.0, 0.68, -0.15);
  controls.enableDamping = true;
  controls.dampingFactor = 0.06;
  controls.minDistance = 1.1;
  controls.maxDistance = 5.4;
  controls.maxPolarAngle = Math.PI * 0.62;
  controls.minPolarAngle = Math.PI * 0.18;
  controls.autoRotate = true;
  controls.autoRotateSpeed = 0.42;
  controls.update();
  if (rig.root) rig.root.rotation.y = rig.catRot.viewer;
  skyGroup.visible = true;
  if (veil) veil.style.display = "none";
  introEl.style.opacity = "1";
  introH1.style.letterSpacing = "0.34em";
  introMark.style.opacity = "1";
  introEl.style.transform = "";
  introRule.style.opacity = "1";
  const tick = (now) => {
    viewerElapsed = (now - clockStart) / 1000;
    // title splash dissolves to the corner brand
    const k = 1 - smooth(3.4, 4.6, viewerElapsed);
    introEl.style.opacity = k.toFixed(4);
    animateLife(viewerElapsed);
    controls.update();
    renderer.render(scene, camera);
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

function onResize() {
  if (capture) return;
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight, false);
}
window.addEventListener("resize", onResize);

// ------------------------------------------------------------------ load
new GLTFLoader().load(
  "../lilith.glb",
  (gltf) => {
    buildAtmosphere(gltf);
    rig.ready = true;
    window.__info = () => ({
      shot,
      gl: renderer.getContext().getParameter(renderer.getContext().VERSION),
      tris: renderer.info.render.triangles,
    });
    if (shot === "viewer") {
      startViewer();
      renderer.render(scene, camera);
      window.__ready = true;
      return;
    }
    renderer.shadowMap.needsUpdate = true;
    applyShot(0);
    renderer.render(scene, camera);
    // Deterministic frame hook used by capture.mjs.
    let first = true;
    window.__renderAt = (t) => {
      if (first) {
        renderer.shadowMap.needsUpdate = true;
        first = false;
      }
      applyShot(t);
      renderer.render(scene, camera);
      return true;
    };
    window.__ready = true;
  },
  undefined,
  (e) => {
    const err = $("err");
    err.style.display = "block";
    err.textContent = "Could not load ../lilith.glb: " + (e && e.message ? e.message : e) + "\nServe the repo root over HTTP (see capture.mjs) instead of opening the file directly.";
    window.__error = String(e && e.message ? e.message : e);
  }
);
