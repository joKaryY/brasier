// Carte « Néon » (toits d'une ville la nuit) : construite avec les fonctions du
// jeu web, exécutée dans la portée du jeu par tools/export_web.js (EXTRA_JS).
// Quatre toits séparés par des ruelles en croix (vide), reliés par des ponts ;
// locaux techniques avec plaques de saut, enseignes lumineuses, ville autour.
(() => {
  const roofTex = canvasTex(512, (g, s) => {
    g.fillStyle = '#3a3a44'; g.fillRect(0, 0, s, s);
    speckle(g, s, 12000, ['#44444f', '#30303a', '#4c4c57', '#2a2a33'], .8);
    grid(g, s, 4, 'rgba(10,10,16,.45)', 4);
    g.fillStyle = 'rgba(20,20,28,.35)'; for (let i = 0; i < 14; i++) { g.beginPath(); g.arc(rand(0, s), rand(0, s), rand(8, 30), 0, 6.28); g.fill(); }
  });
  const concTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#54525e'; g.fillRect(0, 0, s, s);
    speckle(g, s, 5000, ['#5e5c68', '#4a4854', '#686672'], .7);
    g.strokeStyle = 'rgba(20,18,28,.4)'; g.lineWidth = 3; for (let i = 1; i < 4; i++) { g.beginPath(); g.moveTo(0, i * s / 4); g.lineTo(s, i * s / 4); g.stroke(); }
    g.fillStyle = 'rgba(255,61,184,.10)'; g.fillRect(0, s * .5, s, 6);
    cracks(g, s, 2, 'rgba(20,18,28,.4)');
  });
  const metalTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#2e3140'; g.fillRect(0, 0, s, s);
    speckle(g, s, 4000, ['#353848', '#272a37', '#3c3f50'], .6);
    g.strokeStyle = 'rgba(0,0,0,.45)'; g.lineWidth = 3; g.strokeRect(4, 4, s - 8, s - 8); g.strokeRect(s / 2 - 2, 4, 4, s - 8);
    g.fillStyle = 'rgba(160,170,200,.25)'; for (const [x, y] of [[14, 14], [s - 14, 14], [14, s - 14], [s - 14, s - 14]]) { g.beginPath(); g.arc(x, y, 4, 0, 6.28); g.fill(); }
  });
  // façades d'immeubles avec fenêtres allumées
  const winTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#0b0a14'; g.fillRect(0, 0, s, s);
    const cols = ['#ffd27a', '#8fd8ff', '#ff8ad8', '#fff0c0'];
    for (let y = 6; y < s; y += 16) for (let x = 6; x < s; x += 14) { if (Math.random() < .42) { g.fillStyle = cols[(Math.random() * 4) | 0]; g.globalAlpha = rand(.35, 1); g.fillRect(x, y, 8, 9); } }
    g.globalAlpha = 1;
  });
  const mk = (t, k, rough, metal) => { const m = new THREE.MeshStandardMaterial({ map: t, roughness: rough, metalness: metal || 0 }); m.normalMap = normalFromTex(t, k); return m; };
  THEMES.neon = {
    sky: [0x05020d, 0x1a0b33, 0x6a1f74], fog: [0x1c0f30, 48, 190], hemi: [0xb8a8ff, 0x1a1028, .62], sun: [0xc8c0ff, .7], mtn: 0, stars: 1,
    mats: { floor: mk(roofTex, 3, .85), wall: mk(concTex, 3, .85), stone: mk(metalTex, 2.5, .5, .5), crate: THEMES.cratere.mats.crate, glow: new THREE.MeshBasicMaterial({ color: 0xff3db8 }) }
  };
  const NEON = [0xff3db8, 0x3fe0ff, 0xb48cff, 0xffd24a, 0x5dff9a];
  const neonM = NEON.map(c => new THREE.MeshBasicMaterial({ color: c }));
  const darkM = new THREE.MeshStandardMaterial({ color: 0x15141c, roughness: .6, metalness: .4 });
  const winM = new THREE.MeshBasicMaterial({ map: winTex });
  // enseigne lumineuse : cadre sombre, panneau coloré, bandes de « texte »
  function sign(x, y, z, w, h, ry, c) {
    const g = new THREE.Group(); g.position.set(x, y, z); g.rotation.y = ry; mapGroup.add(g);
    const b = new THREE.Mesh(new THREE.BoxGeometry(w + .2, h + .2, .15), darkM); g.add(b);
    const p = new THREE.Mesh(new THREE.PlaneGeometry(w, h), new THREE.MeshBasicMaterial({ color: NEON[c % 5], transparent: true, opacity: .22 })); p.position.z = .08; g.add(p);
    for (const [px, py, pw, ph] of [[0, h / 2, w, .06], [0, -h / 2, w, .06], [-w / 2, 0, .06, h], [w / 2, 0, .06, h]]) { const e = new THREE.Mesh(new THREE.BoxGeometry(pw, ph, .06), neonM[c % 5]); e.position.set(px, py, .1); g.add(e); }
    for (let i = 0; i < 3; i++) { const t = new THREE.Mesh(new THREE.BoxGeometry(w * rand(.35, .8), h * .1, .04), neonM[(c + 1 + i) % 5]); t.position.set(rand(-.1, .1) * w, (1 - i) * h * .25, .11); g.add(t); }
    const glow = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTex, color: NEON[c % 5], transparent: true, opacity: .3, depthWrite: false, blending: THREE.AdditiveBlending })); glow.scale.set(w * 1.8, h * 2, 1); glow.position.z = .4; g.add(glow);
  }
  function acUnit(x, z, r) {
    addBox(x, 0, z, 1.6, 1.1, 1.2, 'stone');
    const f = new THREE.Mesh(new THREE.CylinderGeometry(.42, .42, .05, 16), darkM); f.position.set(x, 1.13, z); mapGroup.add(f);
    const bl = new THREE.Mesh(new THREE.BoxGeometry(.75, .03, .1), new THREE.MeshStandardMaterial({ color: 0x8a8a9a })); bl.position.set(x, 1.16, z); bl.rotation.y = r; mapGroup.add(bl);
  }
  function waterTower(x, z) {
    for (const [lx, lz] of [[-.9, -.9], [.9, -.9], [-.9, .9], [.9, .9]]) { const l = new THREE.Mesh(new THREE.BoxGeometry(.15, 3, .15), darkM); l.position.set(x + lx, 1.5, z + lz); mapGroup.add(l); }
    const t = new THREE.Mesh(new THREE.CylinderGeometry(1.4, 1.4, 2.4, 16), new THREE.MeshStandardMaterial({ color: 0x5a4436, roughness: .9 })); t.position.set(x, 4.2, z); t.castShadow = true; mapGroup.add(t);
    const c = new THREE.Mesh(new THREE.ConeGeometry(1.5, .8, 16), darkM); c.position.set(x, 5.8, z); mapGroup.add(c);
    addBox(x, 0, z, 2.1, 5.4, 2.1, 'wall', { noMesh: true });
  }
  function antenna(x, y, z, h) {
    const a = new THREE.Mesh(new THREE.CylinderGeometry(.04, .07, h, 6), darkM); a.position.set(x, y + h / 2, z); mapGroup.add(a);
    const l = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowTex, color: 0xff3040, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })); l.position.set(x, y + h, z); l.scale.set(.8, .8, 1); mapGroup.add(l);
  }
  MAPS.neon = {
    name: 'Néon', gravity: 22, menuBot: new V3(13, 3, 13),
    spawns: [[0, 0, 27], [0, 0, -27], [27, 0, -27], [-27, 0, 27]], bases: [[0, 0, 29.6], [0, 0, -29.6]],
    hills: [[24, 0, 0], [0, 0, 24], [-24, 0, 0], [0, 0, -24], [13, 3, 13]],
    voids: [{ minx: -4, maxx: 4, minz: -20, maxz: 20 }, { minx: -20, maxx: -4, minz: -4, maxz: 4 }, { minx: 4, maxx: 20, minz: -4, maxz: 4 }],
    build() {
      outerWalls();
      // ruelles : façades qui plongent, rue tout en bas
      for (const v of MAPS.neon.voids) {
        const w = v.maxx - v.minx, d = v.maxz - v.minz, cx = (v.minx + v.maxx) / 2, cz = (v.minz + v.maxz) / 2;
        for (const [x, z, ww, dd] of [[cx, v.minz + .15, w, .3], [cx, v.maxz - .15, w, .3], [v.minx + .15, cz, .3, d], [v.maxx - .15, cz, .3, d]]) {
          const m = new THREE.Mesh(new THREE.BoxGeometry(ww, 24, dd), winM); m.position.set(x, -12.05, z); mapGroup.add(m);
        }
        const b = new THREE.Mesh(new THREE.PlaneGeometry(w, d), new THREE.MeshBasicMaterial({ color: 0x120a1e })); b.rotation.x = -Math.PI / 2; b.position.set(cx, -23.5, cz); mapGroup.add(b);
        // traînées des voitures
        for (let i = 0; i < 3; i++) { const c = new THREE.Mesh(new THREE.BoxGeometry(w > d ? w : .12, .05, w > d ? .12 : d), neonM[i % 2 ? 1 : 3]); c.position.set(cx + (w > d ? 0 : rand(-1.5, 1.5)), -23.4, cz + (w > d ? rand(-1.5, 1.5) : 0)); mapGroup.add(c); }
      }
      // bordures lumineuses des ruelles
      for (const [x, z, w, d] of [[-4, 0, .08, 40], [4, 0, .08, 40], [-12, -4, 16, .08], [-12, 4, 16, .08], [12, -4, 16, .08], [12, 4, 16, .08]]) {
        const m = new THREE.Mesh(new THREE.BoxGeometry(w, .06, d), neonM[1]); m.position.set(x, .03, z); mapGroup.add(m);
      }
      // ponts
      addBridge(12, 0, 3, 8.4); addBridge(-12, 0, 3, 8.4); addBridge(0, 12, 8.4, 3); addBridge(0, -12, 8.4, 3);
      for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
        const q = (sx * sz > 0) ? 0 : 1;
        // local technique avec plaque de saut
        addBox(13 * sx, 0, 13 * sz, 5, 3, 5, 'wall'); deco(13 * sx, 3, 13 * sz, 5.06, .05, 5.06, 'glow');
        addPad(13 * sx, 7 * sz, 13 * sx, 12.5 * sz, 3);
        sign(13 * sx, 1.7, (13 + 2.6) * sz, 3.2, 1.2, sz > 0 ? 0 : Math.PI, q * 2 + (sx > 0 ? 0 : 1));
        antenna(14.5 * sx, 3, 14.5 * sz, 3.5);
        addWeaponSpawn(q ? 'grenade' : 'sniper', 12.5 * sx, 3, 13.5 * sz);
        // climatiseurs, caisses
        acUnit(8 * sx, 22 * sz, .3); acUnit(22 * sx, 8 * sz, 1.2);
        crate(24 * sx, 0, 18 * sz, 1.5, 1.4, true); crate(17 * sx, 0, 26 * sz, 1.5, 1.4, true); crate(9 * sx, 0, 8 * sz, 1.4, 1.3, true);
        // muret
        addBox(20 * sx, 0, 14 * sz, 1, 1.6, 5, 'wall'); deco(20 * sx, 1.6, 14 * sz, 1.04, .05, 5.04, 'glow');
      }
      waterTower(24, 24); waterTower(-24, -24);
      addWeaponSpawn('shotgun', 25, 0, 0); addWeaponSpawn('shotgun', -25, 0, 0);
      addPack(26, 0, 10); addPack(-26, 0, -10); addPack(10, 0, -26); addPack(-10, 0, 26);
      // panneaux publicitaires sur les murs
      for (const sx of [-1, 1]) for (const z of [-16, 16]) sign(sx * 31.85, 4.2, z, 6, 2.6, sx > 0 ? -Math.PI / 2 : Math.PI / 2, (z > 0 ? 0 : 1) + (sx > 0 ? 2 : 3));
      for (const sz of [-1, 1]) for (const x of [-16, 16]) sign(x, 4.2, sz * 31.85, 6, 2.6, sz > 0 ? Math.PI : 0, (x > 0 ? 1 : 4));
      // la ville autour
      for (let i = 0; i < 90; i++) {
        const a = rand(0, 6.28), r = rand(44, 150), h = rand(16, 80), w = rand(7, 16);
        const b = new THREE.Mesh(new THREE.BoxGeometry(w, h, w), winM); b.position.set(Math.cos(a) * r, h / 2 - 25, Math.sin(a) * r); b.rotation.y = rand(0, 1.57); mapGroup.add(b);
        if (i % 3 === 0) { const t = new THREE.Mesh(new THREE.BoxGeometry(w + .1, .4, w + .1), neonM[i % 5]); t.position.set(b.position.x, h - 25 + .2, b.position.z); t.rotation.y = b.rotation.y; mapGroup.add(t); }
        if (i % 4 === 0) antenna(b.position.x, h - 25, b.position.z, rand(4, 9));
      }
      makeAmbient(0xff8ad8, .07, .22, 380, true);
    }
  };
  const old = addAtmos;
  addAtmos = function (id) {
    if (id !== 'neon') return old(id);
    for (const [y, col, op] of [[.25, 0xb48cff, .1], [-8, 0xff5ac8, .3]]) {
      const t = mistTex.clone(); t.needsUpdate = true; t.repeat.set(3, 3); t.wrapS = t.wrapT = THREE.RepeatWrapping;
      const m = new THREE.Mesh(new THREE.PlaneGeometry(HALF * 2.2, HALF * 2.2), new THREE.MeshBasicMaterial({ map: t, color: col, transparent: true, opacity: op, depthWrite: false }));
      m.rotation.x = -Math.PI / 2; m.position.y = y; m.userData.sp = rand(.006, .014) * (mists.length % 2 ? 1 : -1); mapGroup.add(m); mists.push(m);
    }
  };
})();
