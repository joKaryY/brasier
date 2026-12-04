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
  await p.addScriptTag({ url: '/ex/utils/BufferGeometryUtils.js' });
  await p.addScriptTag({ url: '/ex/geometries/RoundedBoxGeometry.js' });
  // carte supplémentaire (EXTRA_JS) et liste des cartes à exporter (MAP_LIST)
  if (process.env.EXTRA_JS) await p.evaluate(code => window.__eval(code), fs.readFileSync(process.env.EXTRA_JS, 'utf8'));
  const MAP_LIST = (process.env.MAP_LIST ?? 'cratere,glacier,station').split(',').filter(Boolean);
  const CHAR_LIST = (process.env.CHAR_LIST || 'pyro,givre,ninja').split(',').filter(Boolean);
  const ONLY_MAPS = !!process.env.ONLY_MAPS;

  const res = await p.evaluate(code => window.__eval(code), '(' + (async (MAP_LIST, ONLY_MAPS, CHAR_LIST) => {
    const files = {}, metas = {};
    const V = () => new THREE.Vector3();
    const r4 = v => Math.round(v * 1e4) / 1e4;
    const toB64 = buf => { let s = ''; const u = new Uint8Array(buf); for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode.apply(null, u.subarray(i, i + 0x8000)); return btoa(s); };
    const glb = obj => new Promise(res => new THREE.GLTFExporter().parse(obj, r => res(r), { binary: true, onlyVisible: false, embedImages: true }));

    // Noms de matériaux : la version Rust s'en sert pour les effets spéciaux.
    function tagMaterial(m) {
      if (!m || m.userData.tagged) return;
      m.userData.tagged = true;
      const tags = [];
      if (m.name) tags.push(m.name);
      if (m.blending === THREE.AdditiveBlending) tags.push('add');
      if (m.map === lavaTex) tags.push('lava');
      if (m.fog === false) tags.push('nofog');
      if (m.isMeshBasicMaterial) tags.push('unlit');
      if (m.transparent && m.opacity < 1) tags.push('alpha');
      if (m.depthWrite === false) tags.push('nodepth');
      m.name = tags.join(' ');
    }
    const hiddenNames = root => { const h = []; root.traverse(o => { if (!o.visible && o.name) h.push(o.name); }); return h; };

    // ---------------------------------------------------------------- cartes
    const tex = new Map([[flashTex, 'flash'], [glowTex, 'glow']]);
    for (const id of MAP_LIST) {
      loadMap(id);
      mapGroup.updateMatrixWorld(true);
      const dyn = new Map();
      const tag = (o, name) => { if (o) { o.name = name; dyn.set(o, name); } };
      obstacles.forEach(o => { if (o.breakable && o.mesh) tag(o.mesh, 'brk_' + o.idx); });
      pads.forEach((pd, i) => tag(pd.ring.parent, 'pad_' + i));
      packs.forEach((pk, i) => tag(pk.mesh, 'pack_' + i));
      wspawns.forEach((w, i) => tag(w.mesh, 'wsp_' + i));
      banners.forEach((bn, i) => tag(bn, 'banner_' + i));
      ships.forEach((s, i) => tag(s, 'ship_' + i));
      mists.forEach((m, i) => tag(m, 'mist_' + i));
      beams.forEach((m, i) => tag(m, 'beam_' + i));
      const dynOf = o => { for (let a = o; a && a !== mapGroup; a = a.parent) if (dyn.has(a)) return a; return null; };

      // Sprites (flammes, halos, lampes) : à part, rendus face caméra côté Rust
      const sprites = [];
      let ambientCfg = null;
      mapGroup.traverse(o => {
        if (o.isSprite) {
          const owner = dynOf(o);
          const pos = V(), sc = V();
          if (owner) { const inv = new THREE.Matrix4().copy(owner.matrixWorld).invert(); pos.setFromMatrixPosition(new THREE.Matrix4().multiplyMatrices(inv, o.matrixWorld)); }
          else o.getWorldPosition(pos);
          o.getWorldScale(sc);
          const ow = owner ? V() : null; if (owner) owner.getWorldScale(ow);
          sprites.push({
            p: [r4(pos.x), r4(pos.y), r4(pos.z)], s: [r4(owner ? o.scale.x : sc.x), r4(owner ? o.scale.y : sc.y)],
            c: o.material.color.getHex(), o: r4(o.material.opacity), tex: tex.get(o.material.map) || 'glow',
            add: o.material.blending === THREE.AdditiveBlending,
            kind: flames.includes(o) ? 'flame' : lampsGlow.includes(o) ? 'lamp' : 'glow',
            parent: owner ? owner.name : null,
          });
        }
      });
      if (ambient) { const m = ambient.p.material; ambientCfg = { color: m.color.getHex(), size: m.size, vy: ambient.vy, count: ambient.count, add: m.blending === THREE.AdditiveBlending }; }

      // Géométrie statique fusionnée par matériau (beaucoup moins d'objets à dessiner)
      const byMat = new Map();
      const pushGeo = (g, m, mat) => {
        let geo = g.index ? g.toNonIndexed() : g.clone();
        geo.applyMatrix4(m);
        for (const k of Object.keys(geo.attributes)) if (!['position', 'normal', 'uv'].includes(k)) geo.deleteAttribute(k);
        if (!geo.attributes.normal) geo.computeVertexNormals();
        if (!geo.attributes.uv) geo.setAttribute('uv', new THREE.Float32BufferAttribute(new Float32Array(geo.attributes.position.count * 2), 2));
        geo.clearGroups();
        if (!byMat.has(mat)) byMat.set(mat, []);
        byMat.get(mat).push(geo);
      };
      mapGroup.traverse(o => {
        if (!(o.isMesh) || dynOf(o) || !o.visible) return;
        let vis = true; for (let a = o; a && a !== mapGroup; a = a.parent) if (!a.visible) vis = false;
        if (!vis || Array.isArray(o.material)) return;
        if (o.isInstancedMesh) {
          const im = new THREE.Matrix4(), w = new THREE.Matrix4();
          for (let i = 0; i < o.count; i++) { o.getMatrixAt(i, im); w.multiplyMatrices(o.matrixWorld, im); pushGeo(o.geometry, w, o.material); }
        } else pushGeo(o.geometry, o.matrixWorld, o.material);
      });
      const out = new THREE.Group(); out.name = 'map_' + id;
      let mi = 0;
      for (const [mat, geos] of byMat) {
        tagMaterial(mat);
        const merged = THREE.BufferGeometryUtils.mergeBufferGeometries(geos, false);
        const mesh = new THREE.Mesh(merged, mat); mesh.name = 'static_' + (mi++); out.add(mesh);
      }
      // Objets animés ou destructibles : nœuds nommés, transformation monde conservée
      for (const [o, name] of dyn) {
        const c = o.clone(true);
        c.traverse(x => { if (x.material && !Array.isArray(x.material)) tagMaterial(x.material); });
        // les sprites sont rendus à part
        const sp = []; c.traverse(x => { if (x.isSprite) sp.push(x); }); sp.forEach(x => x.parent.remove(x));
        o.matrixWorld.decompose(c.position, c.quaternion, c.scale);
        c.name = name; c.visible = true; out.add(c);
      }
      files['map_' + id + '.glb'] = toB64(await glb(out));

      const th = THEMES[id], M = MAPS[id];
      metas[id] = {
        name: M.name, gravity: M.gravity, spawns: M.spawns, bases: M.bases, hills: M.hills,
        menuBot: [M.menuBot.x, M.menuBot.y, M.menuBot.z],
        theme: { sky: th.sky, fog: th.fog, hemi: th.hemi, sun: th.sun, stars: th.stars, sunPos: [sun.position.x, sun.position.y, sun.position.z] },
        obstacles: obstacles.map(o => [r4(o.min.x), r4(o.min.y), r4(o.min.z), r4(o.max.x), r4(o.max.y), r4(o.max.z), o.walk ? 1 : 0, o.breakable ? o.idx : -1]),
        pads: pads.map(pd => [pd.x, pd.y, pd.z, pd.tx, pd.tz, pd.th]),
        packs: packs.map(pk => [pk.pos.x, pk.pos.y, pk.pos.z]),
        wspawns: wspawns.map(w => [w.wid, w.pos.x, w.pos.y, w.pos.z]),
        lavas: lavas.map(l => [l.minx, l.minz, l.maxx, l.maxz]),
        ices: ices.map(c => [c.x, c.z, c.r]),
        voids: voids.map(v => [v.minx, v.minz, v.maxx, v.maxz]),
        bridges: bridges.map(v => [v.minx, v.minz, v.maxx, v.maxz]),
        nav: NAV.map(n => [n.x, n.z, n.n]),
        sprites, ambient: ambientCfg,
      };
    }

    if (ONLY_MAPS) return { files, metas };
    // ---------------------------------------------------------- personnages
    for (const ch of CHAR_LIST) {
      const m = makeModel(ch);
      const names = { root: m.root, body: m.body, head: m.head, legL: m.legL, legR: m.legR, shinL: m.shinL, shinR: m.shinR, armL: m.armL, foreL: m.foreL, armR: m.armR, tip: m.tip, bubble: m.bubble };
      for (const k in names) names[k].name = k;
      for (const w in m.guns) m.guns[w].g.name = 'gun_' + w;
      if (m.embers && m.embers.scarf) m.embers.scarf.name = 'scarf';
      const sp = []; m.root.traverse(x => { if (x.isSprite) sp.push(x); });
      const emberPos = sp.map(x => [x.position.x, x.position.y, x.position.z]);
      sp.forEach(x => x.parent.remove(x));
      m.mat.name = 'mat'; m.acc.name = 'acc';
      for (const mt of m.mats) { if (mt !== m.bubble.material) { mt.transparent = false; mt.opacity = 1; } }
      m.bubble.material.name = 'bubble';
      m.root.traverse(x => { if (x.material && !Array.isArray(x.material)) tagMaterial(x.material); });
      files['char_' + ch + '.glb'] = toB64(await glb(m.root));
      metas['char_' + ch] = { hidden: hiddenNames(m.root), embers: emberPos, guns: Object.fromEntries(Object.entries(m.guns).map(([w, g]) => [w, g.tip])) };
      scene.remove(m.root);
    }

    // ------------------------------------------------------ armes en main
    for (const k in VMAT) VMAT[k].name = k;
    for (const k in WMAT) WMAT[k].name = 'w_' + k;
    for (const wid of ['pistol', 'shotgun', 'sniper', 'grenade']) {
      const root = vguns[wid], u = root.userData, bb = u.b, L = u.lh;
      root.name = 'vm'; bb.g.name = 'gun';
      for (const k of ['slide', 'mag', 'pump', 'bolt', 'drum', 'rh']) if (bb[k]) bb[k].name = k;
      (bb.rounds || []).forEach((r, i) => r.name = 'round_' + i);
      (bb.caps || []).forEach((r, i) => r.name = 'cap_' + i);
      u.flash.name = 'flash';
      L.g.name = 'lh'; L.shell.name = 'lh_shell'; L.mag.name = 'lh_mag'; L.fist.name = 'lh_fist';
      L.fingers.forEach((f, i) => f.name = 'lh_f' + i);
      const c = root.clone(true);
      const rm = []; c.traverse(x => { if (x.isSprite || x.isLight) rm.push(x); }); rm.forEach(x => x.parent.remove(x));
      const orbAnchor = new THREE.Object3D(); orbAnchor.name = 'lh_orb'; orbAnchor.position.copy(L.orb.position);
      c.getObjectByName('lh').add(orbAnchor);
      c.visible = true; c.position.set(0, 0, 0);
      c.traverse(x => { if (x.material && !Array.isArray(x.material)) tagMaterial(x.material); });
      files['vm_' + wid + '.glb'] = toB64(await glb(c));
      metas['vm_' + wid] = {
        hidden: hiddenNames(c).filter(n => n !== 'vm'), base: [u.base.x, u.base.y, u.base.z], mz: bb.mz, my: bb.my,
        ej: bb.ej ? [bb.ej.x, bb.ej.y, bb.ej.z] : null,
        rhRest: bb.rh ? [bb.rh.position.x, bb.rh.position.y, bb.rh.position.z, bb.rh.rotation.x, bb.rh.rotation.y, bb.rh.rotation.z] : null,
        magRest: bb.mag ? [bb.mag.position.x, bb.mag.position.y, bb.mag.position.z] : null,
        pumpRest: bb.pump ? [bb.pump.position.x, bb.pump.position.y, bb.pump.position.z] : null,
      };
    }
    // Poing seul (coup de poing sans arme)
    {
      fist.name = 'fist';
      const c = fist.clone(true); const rm = []; c.traverse(x => { if (x.isSprite) rm.push(x); }); rm.forEach(x => x.parent.remove(x));
      c.position.set(0, 0, 0); c.visible = true;
      c.traverse(x => { if (x.material && !Array.isArray(x.material)) tagMaterial(x.material); });
      files['vm_fist.glb'] = toB64(await glb(c));
    }
    // Règles du jeu, recopiées telles quelles
    metas.rules = { CFG, CHARS: Object.fromEntries(Object.entries(CHARS).map(([k, v]) => [k, { name: v.name, color: v.color, hp: v.hp, speed: v.speed, abil: v.abil, abilCd: v.abilCd, ult: v.ult }])), WEAPONS, MODES, DIFF, PROJ, HOW, BOTNAMES, STYLE };
    return { files, metas };
  }).toString() + ')(' + JSON.stringify(MAP_LIST) + ',' + ONLY_MAPS + ',' + JSON.stringify(CHAR_LIST) + ')');

  for (const [name, b64] of Object.entries(res.files)) {
    fs.writeFileSync(path.join(OUT, name), Buffer.from(b64, 'base64'));
    console.log(name, (Buffer.from(b64, 'base64').length / 1024).toFixed(0) + ' Ko');
  }
  // on fusionne avec le meta.json existant (exports partiels)
  let all = {};
  try { all = JSON.parse(fs.readFileSync(path.join(OUT, 'meta.json'), 'utf8')); } catch (e) {}
  Object.assign(all, res.metas);
  fs.writeFileSync(path.join(OUT, 'meta.json'), JSON.stringify(all));
  console.log('meta.json mis à jour');
  await b.close(); srv.close();
})();
