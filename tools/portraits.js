// Portraits des personnages (images pour le menu), rendus à partir des vrais
// modèles du jeu (makeModel du jeu web + tools/new_chars.js).
//   node tools/portraits.js <dossier_du_jeu_web> <dossier_sortie>
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const WEB = path.resolve(process.argv[2]), OUT = path.resolve(process.argv[3]);
fs.mkdirSync(OUT, { recursive: true });
const html = fs.readFileSync(path.join(WEB, 'index.html'), 'utf8').replace(/^(window\.__dbg=.*)$/m, '$1\nwindow.__eval=s=>eval(s);');
const srv = http.createServer((q, s) => {
  if (q.url === '/') { s.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); s.end(html); return; }
  fs.readFile(path.join(WEB, decodeURIComponent(q.url.split('?')[0])), (e, d) => { if (e) { s.writeHead(404); s.end(); return; } s.writeHead(200); s.end(d); });
}).listen(8824);
(async () => {
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage({ viewport: { width: 640, height: 400 } });
  p.on('pageerror', e => console.error('page error:', e.message));
  await p.goto('http://localhost:8824/');
  await p.waitForTimeout(1500);
  await p.addScriptTag({ url: '/ex/geometries/RoundedBoxGeometry.js' });
  for (const f of ['new_chars.js', process.env.MODEL_JS || 'organic_models.js']) await p.evaluate(code => window.__eval(code), fs.readFileSync(path.join(__dirname, f), 'utf8'));
  const res = await p.evaluate(code => window.__eval(code), '(' + (() => {
    const W = 480, H = 600, out = {};
    const r = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
    r.setSize(W, H); r.setPixelRatio(1); r.toneMapping = THREE.ACESFilmicToneMapping; r.toneMappingExposure = 1.0;
    for (const ch of Object.keys(CHARS)) {
      const sc = new THREE.Scene();
      sc.add(new THREE.HemisphereLight(0xffeedd, 0x2a1820, .55));
      const key = new THREE.DirectionalLight(0xfff4ea, 1.05); key.position.set(-2.5, 4, -4); sc.add(key);
      const rim = new THREE.DirectionalLight(CHARS[ch].color, 1.6); rim.position.set(3, 2.5, 3); sc.add(rim);
      const m = makeModel(ch); scene.remove(m.root); sc.add(m.root);
      m.root.rotation.y = 0.45;
      for (const mt of m.mats) { mt.transparent = false; mt.opacity = 1; }
      m.armR.rotation.x = Math.PI / 2 * .55; m.armR.rotation.z = -.15; m.armL.rotation.x = .25; m.armL.rotation.z = .12;
      if (m.embers && m.embers.scarf) m.embers.scarf.rotation.x = .35;
      m.root.traverse(o => { if (o.isSprite) o.visible = false; });
      const cam = new THREE.PerspectiveCamera(30, W / H, .1, 50); cam.position.set(0, 1.25, -4.6); cam.lookAt(0, 1.0, 0);
      r.render(sc, cam);
      out[ch] = r.domElement.toDataURL('image/png').split(',')[1];
    }
    return out;
  }).toString() + ')()');
  for (const [ch, b64] of Object.entries(res)) fs.writeFileSync(path.join(OUT, ch + '.png'), Buffer.from(b64, 'base64'));
  console.log(Object.keys(res).join(' '));
  await b.close(); srv.close();
})();
