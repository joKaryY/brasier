// Carte « Le Temple perdu » (jungle) : construite avec les fonctions du jeu web,
// exécutée dans la portée du jeu par tools/export_web.js (EXTRA_JS).
// Un ravin coupe la carte en deux, franchi par trois ponts ; de chaque côté une
// pyramide à degrés (fusil de précision au sommet), des ruines et des arbres.
(() => {
  const mossTex = canvasTex(512, (g, s) => {
    g.fillStyle = '#4f6b3a'; g.fillRect(0, 0, s, s);
    speckle(g, s, 14000, ['#5d7a44', '#435c31', '#6b8a4c', '#3a5129', '#7a9455'], .8);
    g.fillStyle = 'rgba(90,80,60,.35)';
    for (let i = 0; i < 30; i++) { const x = rand(0, s), y = rand(0, s), r = rand(10, 40); g.beginPath(); g.arc(x, y, r, 0, 6.28); g.fill(); }
    grid(g, s, 4, 'rgba(30,40,20,.25)', 3);
  });
  const brickTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#6f7562'; g.fillRect(0, 0, s, s);
    speckle(g, s, 5000, ['#7c8370', '#5f6553', '#868c76'], .7);
    g.strokeStyle = 'rgba(30,35,25,.55)'; g.lineWidth = 3;
    for (let i = 0; i < 4; i++) { g.strokeRect(i % 2 ? s / 2 : 0, i * s / 4, s / 2, s / 4); g.strokeRect(i % 2 ? 0 : s / 2, i * s / 4, s / 2, s / 4); }
    g.fillStyle = 'rgba(70,110,45,.55)';
    for (let i = 0; i < 18; i++) { g.fillRect(rand(0, s), rand(0, s * .3), rand(10, 40), rand(4, 12)); }
    cracks(g, s, 3, 'rgba(30,35,25,.5)');
  });
  const templeTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#7d7f6c'; g.fillRect(0, 0, s, s);
    speckle(g, s, 5000, ['#8b8d78', '#6c6e5c', '#959782'], .7);
    g.strokeStyle = 'rgba(35,40,30,.5)'; g.lineWidth = 4; g.strokeRect(6, 6, s - 12, s - 12);
    g.strokeStyle = 'rgba(35,40,30,.35)'; g.lineWidth = 3;
    for (let i = 0; i < 3; i++) { g.beginPath(); g.moveTo(30 + i * 70, 40); g.lineTo(60 + i * 70, 90); g.lineTo(30 + i * 70, 140); g.stroke(); }
    g.fillStyle = 'rgba(70,110,45,.45)'; for (let i = 0; i < 10; i++) g.fillRect(rand(0, s), rand(0, s), rand(8, 30), rand(4, 10));
  });
  const mk = (t, k, rough) => { const m = new THREE.MeshStandardMaterial({ map: t, roughness: rough }); m.normalMap = normalFromTex(t, k); return m; };
  THEMES.jungle = {
    sky: [0x4f86a8, 0x9ccbb8, 0xe6efc8], fog: [0x9fbf98, 38, 165], hemi: [0xeaffdf, 0x2c4527, .78], sun: [0xfff0c8, 1.05], mtn: 0x2c5532, stars: 0,
    mats: { floor: mk(mossTex, 3, .95), wall: mk(brickTex, 3.2, .9), stone: mk(templeTex, 3.2, .9), crate: THEMES.cratere.mats.crate, glow: new THREE.MeshBasicMaterial({ color: 0x6fffc8 }) }
  };
  const trunkM = new THREE.MeshStandardMaterial({ color: 0x5a4330, roughness: .95, flatShading: true });
  const leafM = [0x2f6b2a, 0x3d7d30, 0x285a24].map(c => new THREE.MeshStandardMaterial({ color: c, roughness: .85, flatShading: true }));
  const fernM = new THREE.MeshStandardMaterial({ color: 0x4a8a34, roughness: .8, side: THREE.DoubleSide, flatShading: true });
  const vineM = new THREE.MeshStandardMaterial({ color: 0x3a6e2a, roughness: .9 });
  const rockM = new THREE.MeshStandardMaterial({ color: 0x3f4536, roughness: 1, flatShading: true });
  const waterM = new THREE.MeshBasicMaterial({ color: 0x2f7a78, transparent: true, opacity: .85 });
  const ropeM = new THREE.MeshStandardMaterial({ color: 0x8a6a40, roughness: .9 });
  function tree(x, z, h, solid) {
    const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = rand(0, 6.28); mapGroup.add(g);
    const t = new THREE.Mesh(new THREE.CylinderGeometry(.35, .6, h, 8), trunkM); t.position.y = h / 2; t.castShadow = true; g.add(t);
    for (let i = 0; i < 4; i++) { const r = new THREE.Mesh(new THREE.BoxGeometry(.3, .25, 1.4), trunkM); r.position.set(Math.cos(i * 1.57) * .6, .12, Math.sin(i * 1.57) * .6); r.rotation.y = -i * 1.57; g.add(r); }
    for (let i = 0; i < 5; i++) {
      const c = new THREE.Mesh(new THREE.IcosahedronGeometry(rand(1.6, 2.6), 0), leafM[i % 3]);
      c.position.set(rand(-1.4, 1.4), h + rand(-.6, 1.2), rand(-1.4, 1.4)); c.scale.y = .7; c.castShadow = true; g.add(c);
    }
    if (solid) addBox(x, 0, z, 1, h, 1, 'wall', { noMesh: true });
  }
  function fern(x, z) {
    const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = rand(0, 6.28); mapGroup.add(g);
    for (let i = 0; i < 6; i++) { const f = new THREE.Mesh(new THREE.PlaneGeometry(.35, 1.3), fernM); const a = i / 6 * 6.28; f.position.set(Math.cos(a) * .4, .45, Math.sin(a) * .4); f.rotation.set(-.7, -a + 1.57, 0, 'YXZ'); g.add(f); }
  }
  function vines(x, z, ry, n) {
    const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = ry; mapGroup.add(g);
    for (let i = 0; i < n; i++) { const l = rand(1.5, 4.5); const v = new THREE.Mesh(new THREE.BoxGeometry(.07, l, .07), vineM); v.position.set(rand(-3, 3), 6.9 - l / 2, 0); g.add(v); for (let k = 0; k < 3; k++) { const lf = new THREE.Mesh(new THREE.BoxGeometry(.22, .12, .04), fernM); lf.position.set(v.position.x + .1, 6.9 - rand(0, l), .02); g.add(lf); } }
  }
  // pyramide à degrés de 0,6 m (on la gravit comme un escalier)
  function pyramid(x, z) {
    for (let k = 0; k < 6; k++) addBox(x, k * .6, z, 11 - k * 1.3, .6, 9 - k * 1.0, 'stone');
    const top = 3.6;
    deco(x, top, z, 4.54, .05, 4.04, 'glow');
    for (const sx of [-1, 1]) { addBox(x + 1.8 * sx, top, z, .6, 1.6, .6, 'wall'); deco(x + 1.8 * sx, top + 1.6, z, .7, .08, .7, 'glow'); }
    addBrazier(x, top, z + (z > 0 ? 1.4 : -1.4));
  }
  MAPS.jungle = {
    name: 'Le Temple perdu', gravity: 24, menuBot: new V3(0, 3.6, 17),
    spawns: [[0, 0, 28], [0, 0, -28], [28, 0, -12], [-28, 0, 12]], bases: [[0, 0, 29.6], [0, 0, -29.6]],
    hills: [[0, 3.6, 17], [20, 0, -14], [0, 3.6, -17], [-20, 0, 14], [-16, 0, 26]],
    voids: [{ minx: -32, maxx: 32, minz: -4, maxz: 4 }],
    build() {
      outerWalls(); mountains(THEMES.jungle.mtn, null);
      // le ravin : parois de roche, rivière au fond
      for (const sz of [-1, 1]) {
        const w = new THREE.Mesh(new THREE.BoxGeometry(64, 14, .6), rockM); w.position.set(0, -7.05, 3.7 * sz); mapGroup.add(w);
        deco(0, -.02, 4 * sz, 64, .06, .1, 'glow');
        for (let i = 0; i < 16; i++) { const r = new THREE.Mesh(new THREE.DodecahedronGeometry(rand(.4, 1), 0), rockM); r.position.set(rand(-31, 31), rand(-6, -1), 3.2 * sz); mapGroup.add(r); }
      }
      const water = new THREE.Mesh(new THREE.PlaneGeometry(64, 7.4), waterM); water.rotation.x = -Math.PI / 2; water.position.y = -10; mapGroup.add(water);
      // trois ponts, avec poteaux et cordes
      for (const x of [-18, 0, 18]) {
        addBridge(x, 0, 3, 8.4);
        for (const sx of [-1, 1]) for (const sz of [-1, 1]) { const p = new THREE.Mesh(new THREE.CylinderGeometry(.09, .09, 1.3, 6), trunkM); p.position.set(x + 1.6 * sx, .65, 4.4 * sz); mapGroup.add(p); }
        for (const sx of [-1, 1]) { const r = new THREE.Mesh(new THREE.BoxGeometry(.04, .04, 8.8), ropeM); r.position.set(x + 1.6 * sx, 1.15, 0); mapGroup.add(r); }
      }
      for (const s of [-1, 1]) {
        const P = (x, z) => [x * s, z * s];
        pyramid(0, 17 * s);
        // ruines
        const wall = (x, z, w, h, d) => { const [px, pz] = P(x, z); addBox(px, 0, pz, w, h, d, 'wall'); };
        wall(-12, 12, 6, 2.6, 1); wall(12, 22, 1, 2.6, 6); wall(-22, 8, 4, 1.4, 1);
        { const [x, z] = P(14, 9); addBox(x, 0, z, 1.2, 3.2, 1.2, 'stone'); addBox(x + 2.4 * s, 0, z, 1.2, 1.6, 1.2, 'stone'); }
        { const [x, z] = P(-8, 25); column(x, z, 5, 'stone'); addBox(x, 0, z, 2, 5, 2, 'wall', { noMesh: true }); }
        // terrasse d'angle avec plaque
        { const [x, z] = P(25, 25); addBox(x, 0, z, 6, 3.5, 6, 'stone'); deco(x, 3.5, z, 6.06, .05, 6.06, 'glow'); crate(x - 1.5 * s, 3.5, z - 1.5 * s, 1.4, 1.2); }
        { const [x, z] = P(18, 25), [tx, tz] = P(24, 25); addPad(x, z, tx, tz, 3.5); }
        { const [x, z] = P(25, 25); addWeaponSpawn('grenade', x + .5 * s, 3.5, z + .5 * s); }
        addWeaponSpawn('sniper', 0, 3.6, 17 * s);
        { const [x, z] = P(-10, 8); addWeaponSpawn('shotgun', x, 0, z); }
        // caisses
        for (const [x, z] of [P(6, 9), P(-17, 18), P(22, 12), P(-26, 26)]) crate(x, 0, z, 1.5, 1.4, true);
        { const [x, z] = P(9, 28); crate(x, 0, z, 1.8, 1.5); crate(x + .2, 1.5, z - .1, 1.2); }
        // arbres (troncs solides) et fougères
        for (const [x, z] of [P(-24, 18), P(20, 6), P(-6, 10), P(27, 16), P(-29, 29), P(-14, 29)]) tree(x, z, rand(5, 7), true);
        for (let i = 0; i < 14; i++) { const [x, z] = P(rand(-30, 30), rand(6, 30)); if (Math.abs(x) > 6 || Math.abs(z) > 22 || Math.abs(z) < 12) fern(x, z); }
      }
      addPack(26, 0, 8); addPack(-26, 0, -8); addPack(-14, 0, 22); addPack(14, 0, -22);
      // grands arbres autour de l'arène
      for (let i = 0; i < 26; i++) { const a = i / 26 * 6.28 + rand(-.08, .08), r = rand(38, 60); tree(Math.cos(a) * r, Math.sin(a) * r, rand(12, 20), false); }
      for (const sx of [-1, 1]) for (const z of [-22, -12, 12, 22]) vines(sx * 31.9, z, sx > 0 ? -Math.PI / 2 : Math.PI / 2, 7);
      for (const sz of [-1, 1]) for (const x of [-20, -8, 8, 20]) vines(x, sz * 31.9, sz > 0 ? Math.PI : 0, 7);
      for (const sx of [-1, 1]) for (const z of [-20, 20]) wallLamp(sx * 31.85, 3.1, z, sx > 0 ? -Math.PI / 2 : Math.PI / 2, 0x9effc8);
      rockRing(new THREE.MeshStandardMaterial({ color: 0x55604a, roughness: .95, flatShading: true }), 26);
      makeAmbient(0xd8ff8a, .12, .18, 320, true);
    }
  };
  const old = addAtmos;
  addAtmos = function (id) {
    if (id !== 'jungle') return old(id);
    for (const [y, col, op] of [[.3, 0xcfe8c0, .16], [1.2, 0xd8f0c8, .07], [-6, 0xbfe8d8, .35]]) {
      const t = mistTex.clone(); t.needsUpdate = true; t.repeat.set(3, 3); t.wrapS = t.wrapT = THREE.RepeatWrapping;
      const m = new THREE.Mesh(new THREE.PlaneGeometry(HALF * 2.2, HALF * 2.2), new THREE.MeshBasicMaterial({ map: t, color: col, transparent: true, opacity: op, depthWrite: false }));
      m.rotation.x = -Math.PI / 2; m.position.y = y; m.userData.sp = rand(.006, .014) * (mists.length % 2 ? 1 : -1); mapGroup.add(m); mists.push(m);
    }
  };
})();
