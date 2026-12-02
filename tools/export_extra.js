// Exporte les cartes, personnages et armes du jeu web (Three.js) en glTF binaire
// pour la version Rust, avec les données de jeu de chaque carte en JSON.
//
//   node tools/export_web.js <dossier_du_jeu_web_servi_en_local> <dossier_sortie>
//
// Le dossier du jeu web doit contenir index.html (le jeu) avec three.min.js et ex/
// en local. Le jeu est chargé dans Chromium sans écran ; on reconstruit chaque
// carte avec ses propres fonctions, puis on l'exporte avec GLTFExporter.
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');

const WEB = path.resolve(process.argv[2]);
const OUT = path.resolve(process.argv[3]);
fs.mkdirSync(OUT, { recursive: true });

// Page du jeu, avec une porte d'entrée pour exécuter du code dans sa portée
const html = fs.readFileSync(path.join(WEB, 'index.html'), 'utf8').replace(/^(window\.__dbg=.*)$/m, '$1\nwindow.__eval=s=>eval(s);');
if (!html.includes('window.__eval')) throw new Error('point d’injection introuvable');
const srv = http.createServer((q, s) => {
  if (q.url === '/') { s.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); s.end(html); return; }
  const f = path.join(WEB, decodeURIComponent(q.url.split('?')[0]));
  fs.readFile(f, (e, d) => {
    if (e) { s.writeHead(404); s.end(); return; }
    s.writeHead(200, { 'content-type': f.endsWith('.js') ? 'application/javascript' : 'text/html; charset=utf-8' });
    s.end(d);
  });
}).listen(8823);

(async () => {
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage({ viewport: { width: 640, height: 400 } });
  p.on('pageerror', e => console.error('page error:', e.message));
  await p.goto('http://localhost:8823/');
  await p.waitForTimeout(1500);
  await p.addScriptTag({ url: '/ex/exporters/GLTFExporter.js' });
  const res = await p.evaluate(code => window.__eval(code), '(' + (async () => {
    const files = {}, metas = {};
    const toB64 = buf => { let s = ''; const u = new Uint8Array(buf); for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode.apply(null, u.subarray(i, i + 0x8000)); return btoa(s); };
    const glb = obj => new Promise(res => new THREE.GLTFExporter().parse(obj, r => res(r), { binary: true, onlyVisible: false, embedImages: true }));
    const acc = c => new THREE.MeshBasicMaterial({ color: c });
    // ---- Mitraillette
    function buildSMG(M, o) {
      const g = new THREE.Group(), a = acc(0xffd34a), hi = o.hi;
      bx(g, .062, .078, .3, M.blued, 0, 0, 0); bx(g, .05, .012, .26, M.steel, 0, .045, -.01);
      if (hi) { for (let i = 0; i < 9; i++) bx(g, .02, .006, .012, M.dark, 0, .054, -.11 + i * .025); bx(g, .0015, .008, .2, a, -.0315, .01, -.02); bx(g, .002, .03, .07, M.black, .032, .012, .02); }
      cz(g, .016, .016, .12, M.blued, 0, .012, -.21, 18); cz(g, .024, .024, .14, M.dark, 0, .012, -.32, 20);
      if (hi) for (let i = 0; i < 5; i++) cz(g, .0245, .0245, .006, M.steel, 0, .012, -.27 - i * .024, 20);
      bx(g, .034, .2, .05, M.blued, 0, -.13, -.07, -.08);
      bx(g, .04, .1, .045, M.grip, 0, -.075, -.17, .1);
      bx(g, .048, .13, .07, M.grip, 0, -.09, .07, .28);
      bx(g, .012, .006, .07, M.polymer, 0, -.05, .0); bx(g, .006, .024, .006, M.steel, 0, -.04, .01, .3);
      for (const sx of [-1, 1]) bx(g, .008, .012, .22, M.steel, sx * .022, .0, .25);
      bx(g, .05, .08, .02, M.rubber, 0, -.02, .36);
      bx(g, .016, .02, .03, M.dark, 0, .06, .08); bx(g, .016, .02, .03, M.dark, 0, .06, -.11);
      const rh = o.hands ? gripHand(g, M, 0, -.09, .08, .28) : null;
      return { g, rh, mz: -.4, my: .012 };
    }
    // ---- Arbalète
    function buildCrossbow(M, o) {
      const g = new THREE.Group(), a = acc(0x7fd4ff), hi = o.hi;
      bx(g, .05, .05, .62, M.wood, 0, 0, -.06); bx(g, .03, .014, .6, M.steel, 0, .032, -.07);
      bx(g, .05, .12, .055, M.grip, 0, -.08, .14, .3); bx(g, .055, .09, .24, M.wood, 0, -.02, .34, -.1); bx(g, .058, .1, .022, M.rubber, 0, -.03, .465, -.1);
      for (const sx of [-1, 1]) { const lb = new THREE.Group(); lb.position.set(sx * .02, .03, -.34); lb.rotation.y = sx * -.35; g.add(lb); bx(lb, .3, .03, .028, M.blued, sx * .15, 0, 0); if (hi) bx(lb, .02, .036, .034, M.steel, sx * .29, 0, 0); }
      bx(g, .58, .004, .004, M.white, 0, .03, -.24);
      cz(g, .006, .006, .5, M.steel, 0, .045, -.2, 8); const tip = new THREE.Mesh(new THREE.ConeGeometry(.014, .05, 8), a); tip.rotation.x = -Math.PI / 2; tip.position.set(0, .045, -.47); g.add(tip);
      if (hi) { for (const sx of [-1, 1]) bx(g, .002, .02, .05, a, sx * .007, .052, .03); cz(g, .018, .018, .14, M.blued, 0, .085, -.02, 16); bx(g, .014, .03, .014, M.blued, 0, .062, .02); }
      bx(g, .012, .006, .07, M.polymer, 0, -.04, .08); bx(g, .006, .024, .006, M.steel, 0, -.03, .09, .3);
      const rh = o.hands ? gripHand(g, M, 0, -.1, .14, .3) : null;
      return { g, rh, mz: -.5, my: .045 };
    }
    // ---- Lance-flammes
    function buildFlamer(M, o) {
      const g = new THREE.Group(), hi = o.hi;
      const tankM = new THREE.MeshStandardMaterial({ color: 0xb8321c, roughness: .45, metalness: .3 });
      bx(g, .06, .07, .28, M.dark, 0, 0, 0);
      cz(g, .05, .05, .26, tankM, 0, -.075, -.08, 22); cz(g, .052, .052, .02, M.steel, 0, -.075, .05, 22); cz(g, .052, .052, .02, M.steel, 0, -.075, -.21, 22);
      if (hi) { bx(g, .0015, .03, .16, acc(0xffc46b), -.051, -.075, -.08); cyv(g, .012, .03, M.brass, 0, -.02, -.15, 10); }
      cz(g, .022, .02, .36, M.steel, 0, .012, -.3, 18); cz(g, .03, .03, .05, M.blued, 0, .012, -.49, 18);
      if (hi) { for (let i = 0; i < 4; i++) cz(g, .026, .026, .008, M.dark, 0, .012, -.2 - i * .06, 16); const pil = sph(g, .009, acc(0x5fe6ff), 0, -.012, -.5); pil.name = 'pilot'; }
      bx(g, .045, .11, .05, M.grip, 0, -.06, .1, .28); bx(g, .012, .006, .07, M.polymer, 0, -.04, .04); bx(g, .006, .024, .006, M.steel, 0, -.03, .05, .3);
      bx(g, .036, .08, .045, M.grip, 0, -.04, -.27, .05);
      bx(g, .05, .06, .2, M.polymer, 0, .0, .26); bx(g, .052, .08, .02, M.rubber, 0, -.01, .37);
      const rh = o.hands ? gripHand(g, M, 0, -.07, .1, .28) : null;
      return { g, rh, mz: -.53, my: .012 };
    }
    const builders = { smg: buildSMG, crossbow: buildCrossbow, flamer: buildFlamer };
    const VB = { smg: [.17, -.16, -.46], crossbow: [.17, -.15, -.5], flamer: [.18, -.15, -.52] };
    for (const k in VMAT) VMAT[k].name = k;
    const tag = root => root.traverse(x => { if (x.material && !Array.isArray(x.material)) { const m = x.material; const t = []; if (m.name) t.push(m.name); if (m.blending === THREE.AdditiveBlending) t.push('add'); if (m.isMeshBasicMaterial) t.push('unlit'); m.name = t.join(' '); } });
    for (const wid of ['smg', 'crossbow', 'flamer']) {
      const bb = builders[wid](VMAT, { hi: true, hands: true });
      const root = new THREE.Group(); root.name = 'vm'; bb.g.name = 'gun'; root.add(bb.g); if (bb.rh) bb.rh.name = 'rh';
      const fl = new THREE.Group(); fl.name = 'flash'; fl.position.set(0, bb.my, bb.mz - .04); root.add(fl);
      const big = wid === 'flamer' ? 1.6 : 1;
      const fm = () => { const m = flashMat(); m.name = 'add unlit'; return m; };
      const f1 = new THREE.Mesh(new THREE.PlaneGeometry(.24 * big, .24 * big), fm()); fl.add(f1);
      const f2 = new THREE.Mesh(new THREE.PlaneGeometry(.36 * big, .1 * big), fm()); f2.rotation.y = Math.PI / 2; f2.position.z = -.12 * big; fl.add(f2);
      const L = leftHand(VMAT); bb.g.add(L.g); L.g.name = 'lh'; L.shell.name = 'lh_shell'; L.mag.name = 'lh_mag'; L.fist.name = 'lh_fist'; L.fingers.forEach((f, i) => f.name = 'lh_f' + i);
      L.g.remove(L.orb); const oa = new THREE.Object3D(); oa.name = 'lh_orb'; oa.position.copy(L.orb.position); L.g.add(oa);
      tag(root);
      files['vm_' + wid + '.glb'] = toB64(await glb(root));
      const hidden = []; root.traverse(o => { if (!o.visible && o.name) hidden.push(o.name); }); hidden.push('flash');
      metas['vm_' + wid] = { hidden, base: VB[wid], mz: bb.mz, my: bb.my, ej: null, rhRest: null, magRest: null, pumpRest: null };
      const w = builders[wid](WMAT, { hi: true, hands: false }); w.g.scale.setScalar(1.6); const wr = new THREE.Group(); wr.add(w.g); tag(wr);
      files['wm_' + wid + '.glb'] = toB64(await glb(wr));
    }
    return { files, metas };
  }).toString() + ')()');
  for (const [name, b64] of Object.entries(res.files)) { fs.writeFileSync(path.join(OUT, name), Buffer.from(b64, 'base64')); console.log(name, (Buffer.from(b64, 'base64').length / 1024).toFixed(0) + ' Ko'); }
  const metaPath = path.join(OUT, 'meta.json'); const meta = JSON.parse(fs.readFileSync(metaPath, 'utf8')); Object.assign(meta, res.metas); fs.writeFileSync(metaPath, JSON.stringify(meta));
  console.log('meta.json mis à jour'); await b.close(); srv.close();
})();
