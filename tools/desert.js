// Carte « L'Oasis » (désert) : construite avec les fonctions du jeu web,
// exécutée dans la portée du jeu par tools/export_web.js (EXTRA_JS).
(() => {
  const sandTex = canvasTex(512, (g, s) => {
    g.fillStyle = '#c9a26a'; g.fillRect(0, 0, s, s);
    speckle(g, s, 12000, ['#d8b47c', '#b8915c', '#e2c48f', '#a88150'], .8);
    g.strokeStyle = 'rgba(120,85,45,.18)'; g.lineWidth = 3;
    for (let i = 0; i < 9; i++) { const y0 = rand(0, s); g.beginPath(); for (let x = 0; x <= s; x += 8) { const y = y0 + Math.sin(x * .03 + i) * 9; x ? g.lineTo(x, y) : g.moveTo(x, y); } g.stroke(); }
    grid(g, s, 4, 'rgba(110,80,45,.22)', 3);
  });
  const sandstoneTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#b98a58'; g.fillRect(0, 0, s, s);
    speckle(g, s, 5000, ['#c99a66', '#a57848', '#d4a874'], .7);
    g.strokeStyle = 'rgba(70,45,25,.45)'; g.lineWidth = 3;
    for (let i = 0; i < 4; i++) { g.strokeRect(i % 2 ? s / 2 : 0, i * s / 4, s / 2, s / 4); g.strokeRect(i % 2 ? 0 : s / 2, i * s / 4, s / 2, s / 4); }
    g.fillStyle = 'rgba(255,230,180,.25)'; for (let i = 0; i < 4; i++) g.fillRect(0, i * s / 4 + 2, s, 2);
  });
  const ruinTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#a77a4c'; g.fillRect(0, 0, s, s);
    speckle(g, s, 5000, ['#b88a5a', '#93683e', '#c49866'], .7);
    g.strokeStyle = 'rgba(60,38,20,.4)'; g.lineWidth = 3; g.strokeRect(2, 2, s / 2 - 4, s / 2 - 4); g.strokeRect(s / 2 + 2, 2, s / 2 - 4, s / 2 - 4); g.strokeRect(2, s / 2 + 2, s - 4, s / 2 - 4);
    cracks(g, s, 4, 'rgba(60,38,20,.5)');
  });
  const mk = (t, k, rough) => { const m = new THREE.MeshStandardMaterial({ map: t, roughness: rough }); m.normalMap = normalFromTex(t, k); return m; };
  THEMES.desert = {
    sky: [0x2f63a3, 0x8cbce4, 0xffe6b8], fog: [0xe9cfa6, 55, 200], hemi: [0xfff3df, 0x8a6a4a, .72], sun: [0xfff0d2, 1.2], mtn: 0xc99a62, stars: 0,
    mats: { floor: mk(sandTex, 3, .95), wall: mk(sandstoneTex, 3.2, .9), stone: mk(ruinTex, 3.2, .9), crate: THEMES.cratere.mats.crate, glow: new THREE.MeshBasicMaterial({ color: 0xffb84a }) }
  };
  const trunkM = new THREE.MeshStandardMaterial({ color: 0x6b4a2c, roughness: .95, flatShading: true });
  const leafM = new THREE.MeshStandardMaterial({ color: 0x4f7a2e, roughness: .8, side: THREE.DoubleSide, flatShading: true });
  const cactusM = new THREE.MeshStandardMaterial({ color: 0x5f8a3a, roughness: .85, flatShading: true });
  const clothM = [0xc8452c, 0x2f6fa8, 0xe0a33a].map(c => new THREE.MeshStandardMaterial({ color: c, roughness: .9, side: THREE.DoubleSide }));
  function palm(x, z, h) {
    const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = rand(0, 6.28); mapGroup.add(g);
    let px = 0, py = 0; const lean = rand(.04, .1);
    for (let i = 0; i < 7; i++) { const seg = new THREE.Mesh(new THREE.CylinderGeometry(.16 - i * .012, .2 - i * .012, h / 7, 7), trunkM); px += lean * h / 7; seg.position.set(px, py + h / 14, 0); seg.rotation.z = -lean * 1.2; seg.castShadow = true; g.add(seg); py += h / 7; }
    for (let i = 0; i < 8; i++) { const a = i / 8 * 6.28; const f = new THREE.Mesh(new THREE.BoxGeometry(2.4, .04, .5), leafM); f.position.set(px + Math.cos(a) * 1.1, py - .1, Math.sin(a) * 1.1); f.rotation.set(0, -a, -.45); f.castShadow = true; g.add(f); }
  }
  function cactus(x, z, h) {
    const g = new THREE.Group(); g.position.set(x, 0, z); mapGroup.add(g);
    const c = new THREE.Mesh(new THREE.CylinderGeometry(.22, .26, h, 8), cactusM); c.position.y = h / 2; c.castShadow = true; g.add(c);
    for (const s of [-1, 1]) { const arm = new THREE.Mesh(new THREE.CylinderGeometry(.14, .14, h * .35, 8), cactusM); arm.position.set(s * .42, h * .55, 0); arm.castShadow = true; g.add(arm); const j = new THREE.Mesh(new THREE.CylinderGeometry(.12, .12, .42, 8), cactusM); j.rotation.z = Math.PI / 2; j.position.set(s * .25, h * .4, 0); g.add(j); }
  }
  function awning(x, z, ry, col) {
    const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = ry; mapGroup.add(g);
    for (const [px, pz] of [[-1.3, -.8], [1.3, -.8], [-1.3, .8], [1.3, .8]]) { const p = new THREE.Mesh(new THREE.CylinderGeometry(.05, .05, 2.4, 6), trunkM); p.position.set(px, 1.2, pz); g.add(p); }
    const cl = new THREE.Mesh(new THREE.PlaneGeometry(2.9, 1.9), clothM[col % 3]); cl.rotation.x = -Math.PI / 2 + .12; cl.position.y = 2.4; cl.castShadow = true; g.add(cl);
  }
  MAPS.desert = {
    name: 'L’Oasis', gravity: 24, menuBot: new V3(0, 3, 0),
    spawns: [[0, 0, 27], [0, 0, -27], [27, 0, -14], [-27, 0, 14]], bases: [[0, 0, 29.6], [0, 0, -29.6]],
    hills: [[0, 3, 0], [22, 0, 6], [0, 0, -15], [-22, 0, -6], [0, 0, 15]],
    build() {
      outerWalls(); mountains(THEMES.desert.mtn, null);
      // temple central en ruine
      addBox(0, 0, 0, 9, 3, 9, 'stone');
      for (const [ex, ez] of [[0, -4.47], [0, 4.47]]) deco(ex, 3, ez, 9, .05, .06, 'glow');
      for (const [ex, ez] of [[-4.47, 0], [4.47, 0]]) deco(ex, 3, ez, .06, .05, 9, 'glow');
      for (let k = 1; k <= 5; k++) { const off = 4.5 + (5 - k) + .5; addBox(off, 0, 0, 1, k * .6, 3, 'stone'); addBox(-off, 0, 0, 1, k * .6, 3, 'stone'); }
      for (const sx of [-1, 1]) for (const sz of [-1, 1]) { addBox(3.4 * sx, 3, 3.4 * sz, 1.2, rand(1.2, 2.6), 1.2, 'wall'); }
      addBrazier(0, 3, 0);
      crate(2, 3, -1.5, 1.2, 0, true); crate(-2, 3, 1.5, 1.2, 0, true);
      // obélisques
      for (const sx of [-1, 1]) for (const sz of [-1, 1]) { addBox(14 * sx, 0, 14 * sz, 2, 8, 2, 'wall', { noMesh: true }); column(14 * sx, 14 * sz, 8, 'basalt'); }
      // murets de dunes
      addBox(20, 0, 0, 1, 2.2, 12, 'wall'); addBox(-20, 0, 0, 1, 2.2, 12, 'wall'); addBox(0, 0, 20, 12, 2.2, 1, 'wall'); addBox(0, 0, -20, 12, 2.2, 1, 'wall');
      deco(20, 2.2, 0, 1.04, .06, 12.04, 'glow'); deco(-20, 2.2, 0, 1.04, .06, 12.04, 'glow'); deco(0, 2.2, 20, 12.04, .06, 1.04, 'glow'); deco(0, 2.2, -20, 12.04, .06, 1.04, 'glow');
      // terrasses dans les coins, avec plaques pour y monter
      addBox(24, 0, 24, 6, 3.5, 6, 'stone'); addBox(-24, 0, -24, 6, 3.5, 6, 'stone');
      deco(24, 3.5, 24, 6.06, .05, 6.06, 'glow'); deco(-24, 3.5, -24, 6.06, .05, 6.06, 'glow');
      crate(22.5, 3.5, 22.5, 1.4, 1.2); crate(-22.5, 3.5, -22.5, 1.4, 1.2);
      addBrazier(25.8, 3.5, 25.8); addBrazier(-25.8, 3.5, -25.8);
      addBox(24, 0, -24, 5, 1.6, 1, 'wall'); addBox(-24, 0, 24, 5, 1.6, 1, 'wall'); addBox(27, 0, -20, 1, 1.6, 5, 'wall'); addBox(-27, 0, 20, 1, 1.6, 5, 'wall');
      // marché : caisses et étals
      for (const [x, z] of [[9, 9], [-9, -9], [9, -9], [-9, 9], [24, 10], [-24, -10]]) crate(x, 0, z, 1.6, 1.5, true);
      for (const [x, z] of [[11, 25], [-11, -25]]) { crate(x, 0, z, 1.8, 1.5); crate(x + .2, 1.5, z - .1, 1.2); }
      awning(11, 22, 0, 0); awning(-11, -22, Math.PI, 1); awning(25, -6, Math.PI / 2, 2); awning(-25, 6, -Math.PI / 2, 0);
      // fosses de braises
      addLava(-8, 15, 5, 3.5); addLava(8, -15, 5, 3.5);
      addPad(17, 17, 22.5, 22.5, 3.5); addPad(-17, -17, -22.5, -22.5, 3.5); addPad(7, 0, 3, 0, 3); addPad(-7, 0, -3, 0, 3);
      addPack(0, 3, 0); addPack(27, 0, 0); addPack(-27, 0, 0);
      addWeaponSpawn('sniper', 24.5, 3.5, 24); addWeaponSpawn('grenade', -24.5, 3.5, -24); addWeaponSpawn('shotgun', 12, 0, 0); addWeaponSpawn('shotgun', -12, 0, 0);
      // végétation et décor
      for (const [x, z] of [[29, 29], [-29, 29], [29, -29], [-29, -29], [17, -26], [-17, 26], [28, 8], [-28, -8]]) palm(x, z, rand(5, 7.5));
      for (const [x, z] of [[6, 27], [-6, -27], [27, 18], [-27, -18], [15, 4], [-15, -4]]) cactus(x, z, rand(1.4, 2.2));
      for (const sx of [-1, 1]) for (const z of [-9, 9]) hangBanner(sx * 31.94, 6.35, z, sx > 0 ? -Math.PI / 2 : Math.PI / 2);
      for (const sx of [-1, 1]) for (const z of [-22, 0, 22]) wallLamp(sx * 31.85, 3.1, z, sx > 0 ? -Math.PI / 2 : Math.PI / 2, 0xffc46b);
      rockRing(new THREE.MeshStandardMaterial({ color: 0xa8804e, roughness: .95, flatShading: true }), 30);
      makeAmbient(0xf0d8a8, .1, .35, 400, false);
    }
  };
})();
// brume de sable et rayons de soleil propres à la carte
(() => {
  const old = addAtmos;
  addAtmos = function (id) {
    if (id !== 'desert') return old(id);
    for (const [y, col, op] of [[.3, 0xf3dcb4, .12], [1.1, 0xf6e2c0, .06]]) {
      const t = mistTex.clone(); t.needsUpdate = true; t.repeat.set(3, 3); t.wrapS = t.wrapT = THREE.RepeatWrapping;
      const m = new THREE.Mesh(new THREE.PlaneGeometry(HALF * 2.2, HALF * 2.2), new THREE.MeshBasicMaterial({ map: t, color: col, transparent: true, opacity: op, depthWrite: false }));
      m.rotation.x = -Math.PI / 2; m.position.y = y; m.userData.sp = rand(.006, .014) * (mists.length % 2 ? 1 : -1); mapGroup.add(m); mists.push(m);
    }
  };
})();
