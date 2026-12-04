// Modèles « organiques » des 7 personnages (version PC 0.8) : corps sculpté en
// capsules effilées, sphères et plaques courbes ; proportions de héros (épaules
// larges, mains et bottes généreuses), matières texturées (tissu, cuir, métal
// brossé), armures détaillées et visages expressifs.
// Exécuté dans la portée du jeu web après tools/new_chars.js. Les articulations
// gardent leurs noms et leurs positions (body, head, armL, foreL, armR, legL,
// shinL…) : le jeu Rust les anime comme avant.
(() => {
  const RB = THREE.RoundedBoxGeometry;
  function capsule(rt, rb, h, seg) {
    const pts = [], n = 8;
    for (let i = 0; i <= n; i++) { const a = -Math.PI / 2 + (i / n) * Math.PI / 2; pts.push(new THREE.Vector2(Math.cos(a) * rb, -h / 2 + Math.sin(a) * rb)); }
    for (let i = 0; i <= n; i++) { const a = (i / n) * Math.PI / 2; pts.push(new THREE.Vector2(Math.cos(a) * rt, h / 2 + Math.sin(a) * rt)); }
    pts[0].x = 0.0001; pts[pts.length - 1].x = 0.0001;
    return new THREE.LatheGeometry(pts, seg || 18);
  }
  const V2 = (prof) => prof.map(([r, y]) => new THREE.Vector2(Math.max(r, .0001), y));
  const lathe = (prof, seg, p0, pl) => new THREE.LatheGeometry(V2(prof), seg || 24, p0 || 0, pl || Math.PI * 2);

  // matières : textures neutres (grises) teintées par la couleur du matériau
  const fabricTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#9a9a9a'; g.fillRect(0, 0, s, s);
    for (let y = 0; y < s; y += 4) { g.fillStyle = y % 8 ? 'rgba(255,255,255,.04)' : 'rgba(0,0,0,.05)'; g.fillRect(0, y, s, 2); }
    for (let x = 0; x < s; x += 4) { g.fillStyle = x % 8 ? 'rgba(255,255,255,.03)' : 'rgba(0,0,0,.04)'; g.fillRect(x, 0, 2, s); }
    speckle(g, s, 3000, ['#b0b0b0', '#808080'], .35);
  });
  const leatherTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#8c8c8c'; g.fillRect(0, 0, s, s);
    speckle(g, s, 9000, ['#9c9c9c', '#7a7a7a', '#a8a8a8'], .5);
    g.strokeStyle = 'rgba(0,0,0,.18)'; g.lineWidth = 1.5;
    for (let i = 0; i < 26; i++) { g.beginPath(); const x = rand(0, s), y = rand(0, s); g.moveTo(x, y); g.quadraticCurveTo(x + rand(-20, 20), y + rand(-20, 20), x + rand(-30, 30), y + rand(-30, 30)); g.stroke(); }
  });
  const armorTex = canvasTex(256, (g, s) => {
    g.fillStyle = '#a0a0a0'; g.fillRect(0, 0, s, s);
    for (let i = 0; i < 600; i++) { g.fillStyle = Math.random() < .5 ? 'rgba(255,255,255,.06)' : 'rgba(0,0,0,.06)'; g.fillRect(0, rand(0, s), s, rand(.5, 1.5)); }
    g.strokeStyle = 'rgba(0,0,0,.35)'; g.lineWidth = 2;
    g.strokeRect(8, 8, s - 16, s - 16); g.beginPath(); g.moveTo(s / 2, 8); g.lineTo(s / 2, s - 8); g.stroke();
    g.fillStyle = 'rgba(0,0,0,.4)'; for (const [x, y] of [[18, 18], [s - 18, 18], [18, s - 18], [s - 18, s - 18]]) { g.beginPath(); g.arc(x, y, 3, 0, 6.28); g.fill(); }
  });
  const rockTex = canvasTex(256, (g, s) => { g.fillStyle = '#909090'; g.fillRect(0, 0, s, s); speckle(g, s, 12000, ['#a8a8a8', '#787878', '#606060'], .8); cracks(g, s, 6, 'rgba(0,0,0,.45)'); });
  const nFabric = normalFromTex(fabricTex, 1.2), nLeather = normalFromTex(leatherTex, 1.5), nArmor = normalFromTex(armorTex, 2), nRock = normalFromTex(rockTex, 3);

  makeModel = function (ch) {
    ch = CHARS[ch] ? ch : 'pyro';
    const S = STYLE[ch], k = S.bulk;
    const root = new THREE.Group(), body = new THREE.Group(); root.add(body);
    const M = (o) => new THREE.MeshStandardMaterial(Object.assign({ transparent: true }, o));
    const golem = ch === 'golem';
    const mat = golem ? M({ color: S.main, roughness: .95, map: rockTex, normalMap: nRock }) : M({ color: S.main, roughness: Math.max(.3, S.rough - .1), metalness: S.metal, map: armorTex, normalMap: nArmor });
    const sec = M({ color: S.sec, roughness: .8, metalness: .05, map: fabricTex, normalMap: nFabric });
    const acc = M({ color: S.acc, emissive: S.acc, emissiveIntensity: 1.25 });
    const dark = M({ color: 0x1b1820, roughness: .7, metalness: .1, map: leatherTex, normalMap: nLeather });
    const sole = M({ color: 0x0b0a0e, roughness: .9 });
    const trim = M({ color: 0xb4b8c2, roughness: .25, metalness: .9 });
    const skin = M({ color: 0xead8ce, roughness: .55 });
    const white = M({ color: 0xffffff, roughness: .3 });
    const wacc = new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true });
    const add = (par, geo, m, x, y, z, rx, ry, rz, sx, sy, sz) => { const o = new THREE.Mesh(geo, m); o.position.set(x || 0, y || 0, z || 0); o.rotation.set(rx || 0, ry || 0, rz || 0); o.scale.set(sx || 1, sy || sx || 1, sz || sx || 1); o.castShadow = true; par.add(o); return o; };
    const ball = (par, r, m, x, y, z, sx, sy, sz) => add(par, new THREE.SphereGeometry(r, 22, 16), m, x, y, z, 0, 0, 0, sx, sy, sz);
    const caps = (par, rt, rb, h, m, x, y, z, rx, rz) => add(par, capsule(rt, rb, h), m, x, y, z, rx, 0, rz);
    const box = (par, w, h, d, m, x, y, z, rx, ry, rz) => add(par, RB ? new RB(w, h, d, 3, Math.min(w, h, d) * .45) : new THREE.BoxGeometry(w, h, d), m, x, y, z, rx, ry, rz);
    const torus = (par, r, t, m, x, y, z, rx, ry, rz, arc) => add(par, new THREE.TorusGeometry(r, t, 10, 28, arc || Math.PI * 2), m, x, y, z, rx, ry, rz);
    const gem = (par, s, m, x, y, z, sx, sy, sz, rz) => add(par, new THREE.OctahedronGeometry(s), m, x, y, z, 0, 0, rz, sx, sy, sz);
    const cone = (par, r, h, m, x, y, z, rx, rz) => add(par, new THREE.ConeGeometry(r, h, 16), m, x, y, z, rx, 0, rz);
    const dome = (par, r, m, x, y, z, sx, sy, sz, rz, cut) => add(par, new THREE.SphereGeometry(r, 20, 12, 0, Math.PI * 2, 0, cut || Math.PI / 2), m, x, y, z, 0, 0, rz, sx, sy, sz);
    // bande courbe sur la face avant d'une sphère (visières, plaques)
    const band = (par, r, m, y0, h, w, x, y, z, sx, sy, sz) => add(par, new THREE.SphereGeometry(r, 24, 6, Math.PI * 1.5 - w / 2, w, y0, h), m, x, y, z, 0, 0, 0, sx, sy, sz);
    const cloth = (m) => { const c = m.clone(); c.side = THREE.DoubleSide; return c; };
    const slim = ch === 'ninja' || ch === 'spectre', caped = ['givre', 'spectre', 'vampire'].includes(ch);
    const g = golem ? 1.35 : 1;

    // ---------------- torse de héros
    ball(body, .19, sec, 0, .97, 0, 1.4 * k, .9, 1.05); // bassin
    torus(body, .215 * k, .035, dark, 0, 1.06, 0, Math.PI / 2, 0, 0); // ceinture
    box(body, .12, .08, .045, trim, 0, 1.06, -.205); box(body, .07, .045, .02, acc, 0, 1.06, -.23);
    for (const sx of [-1, 1]) box(body, .09, .11, .07, dark, .2 * sx * k, 1.0, -.13, 0, .3 * sx, 0);
    add(body, lathe([[.17 * k, 1.08], [.165 * k, 1.16], [.2 * k, 1.27], [.28 * k, 1.39], [.3 * k, 1.47], [.24 * k, 1.56], [.11, 1.6]], 28), mat, 0, 0, 0, 0, 0, 0, 1, 1, .72);
    // abdominaux segmentés et pectoraux
    for (let r = 0; r < 3; r++) for (const sx of [-1, 1]) box(body, .075 * k, .05, .04, sec, .045 * sx * k, 1.13 + r * .055, -.125 - r * .006);
    for (const sx of [-1, 1]) add(body, new THREE.SphereGeometry(.12 * k, 18, 12, 0, Math.PI * 2, 0, Math.PI * .55), mat, .1 * sx * k, 1.42, -.1, -Math.PI / 2 + .25, 0, 0, 1, .55, .8);
    box(body, .09, .09, .03, acc, 0, 1.43, -.2);
    caps(body, .065, .07, .05, ch === 'vampire' || ch === 'givre' ? skin : sec, 0, 1.64, 0); // cou
    torus(body, .11, .035, sec, 0, 1.6, 0, Math.PI / 2, 0, 0); // col
    if (!caped) { box(body, .34 * k, .34, .13, dark, 0, 1.36, .19); box(body, .26 * k, .04, .02, acc, 0, 1.42, .262); for (const sx of [-1, 1]) caps(body, .02, .02, .3, dark, .15 * sx * k, 1.36, -.02, .25, 0); }

    const head = new THREE.Group(); head.position.y = 1.81; body.add(head);
    const H = 1.08; // tête un peu plus grande (style héros)
    head.scale.setScalar(H);
    const embers = [];
    let glove = dark, pad = mat;

    if (ch === 'pyro') {
      ball(head, .17, mat, 0, 0, 0, 1, 1.05, 1.05);
      band(head, .184, acc, Math.PI * .42, Math.PI * .14, Math.PI * .62, 0, 0, 0, 1, 1.05, 1.05); // visière
      band(head, .186, dark, Math.PI * .4, Math.PI * .03, Math.PI * .66, 0, 0, 0, 1, 1.05, 1.05);
      box(head, .14, .1, .09, sec, 0, -.11, -.13); for (let i = 0; i < 3; i++) box(head, .11, .012, .01, dark, 0, -.085 - i * .025, -.177);
      for (const sx of [-1, 1]) caps(head, .025, .025, .04, trim, .08 * sx, -.12, -.15, Math.PI / 2, 0);
      for (let i = 0; i < 5; i++) cone(head, .032, .14 + i * .025, acc, 0, .17 + i * .012, .1 - i * .06, -.35 - i * .1, 0);
      torus(head, .175, .022, sec, 0, -.07, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) {
        dome(body, .17, mat, .4 * sx * k, 1.53, 0, 1.05, .8, 1.08, -.3 * sx); dome(body, .13, sec, .43 * sx * k, 1.49, 0, 1, .9, 1, -.5 * sx);
        torus(body, .165, .013, acc, .4 * sx * k, 1.53, 0, Math.PI / 2, 0, -.3 * sx);
        const e = new THREE.Sprite(new THREE.SpriteMaterial({ map: flashTex, color: 0xff8a3a, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })); e.position.set(.4 * sx * k, 1.72, 0); e.scale.set(.35, .45, 1); body.add(e); embers.push(e);
        caps(body, .065, .065, .28, trim, .1 * sx, 1.38, .31); ball(body, .067, acc, .1 * sx, 1.56, .31, 1, .5, 1); torus(body, .067, .01, dark, .1 * sx, 1.3, .31, Math.PI / 2, 0, 0);
      }
      add(body, new THREE.TorusGeometry(.2, .018, 8, 20, Math.PI * .8), dark, .2, 1.2, .26, 0, Math.PI / 2, -.4); // tuyau
      glove = acc;
    } else if (ch === 'givre') {
      ball(head, .14, skin, 0, -.02, -.005, 1, 1.08, 1);
      for (const sx of [-1, 1]) { ball(head, .028, white, .05 * sx, 0, -.12, 1, .8, .5); ball(head, .016, acc, .05 * sx, 0, -.133); box(head, .05, .01, .01, M({ color: 0xc8d8e8 }), .052 * sx, .04, -.13, 0, 0, .15 * sx); }
      box(head, .04, .008, .01, M({ color: 0xb07a80 }), 0, -.08, -.13);
      { const hood = add(head, new THREE.LatheGeometry(V2([[.0, .26], [.1, .24], [.18, .14], [.205, 0], [.2, -.12], [.17, -.2]]), 24, Math.PI + .55, Math.PI * 2 - 1.1), cloth(mat), 0, 0, .02); hood.scale.set(1, 1.02, 1.05); }
      for (let i = 0; i < 5; i++) gem(head, .045 + (i === 2 ? .03 : 0), acc, (i - 2) * .075, .23 + (i === 2 ? .06 : 0) - Math.abs(i - 2) * .02, .02, .5, 2, .5, (i - 2) * -.25);
      add(body, lathe([[.21 * k, 1.12], [.26 * k, .9], [.32 * k, .62], [.35 * k, .53]], 28, Math.PI * .15, Math.PI * 1.7), cloth(mat), 0, 0, .02, 0, 0, 0, 1, 1, .85); // manteau ouvert devant
      torus(body, .345 * k, .012, acc, 0, .54, .02, Math.PI / 2, 0, Math.PI * .5, Math.PI * 1.7);
      for (const sx of [-1, 1]) { dome(body, .15, mat, .38 * sx * k, 1.53, 0, 1, .7, 1.05, -.25 * sx); for (let i = 0; i < 3; i++) gem(body, .055 + i * .015, acc, .38 * sx * k + (i - 1) * .06 * sx, 1.63 + i * .03, (i - 1) * .05, .6, 1.8, .6, -.35 * sx + (i - 1) * .25); }
      torus(body, .12, .025, M({ color: 0xffffff, roughness: .9 }), 0, 1.6, 0, Math.PI / 2, 0, 0); // col de fourrure
    } else if (ch === 'ninja') {
      ball(head, .155, mat, 0, 0, 0, 1, 1.06, 1.06);
      torus(head, .162, .026, acc, 0, .05, 0, Math.PI / 2, 0, 0);
      add(head, new THREE.SphereGeometry(.162, 20, 8, 0, Math.PI * 2, Math.PI * .56, Math.PI * .44), sec, 0, 0, 0); // masque
      band(head, .158, skin, Math.PI * .44, Math.PI * .1, Math.PI * .5, 0, 0, 0, 1, 1.06, 1.06); // bande des yeux
      for (const sx of [-1, 1]) { box(head, .045, .018, .02, M({ color: 0x1a1020 }), .05 * sx, .0, -.162); box(head, .05, .01, .01, M({ color: 0x1a1020 }), .05 * sx, .03, -.16, 0, 0, -.25 * sx); }
      const scarf = new THREE.Group(); scarf.position.set(0, 1.86, .15); body.add(scarf);
      box(scarf, .08, .02, .44, acc, -.05, 0, .22); box(scarf, .07, .02, .36, acc, .05, -.02, .18, 0, .15);
      embers.scarf = scarf;
      const kat = new THREE.Group(); kat.position.set(0, 1.3, .23); kat.rotation.z = .7; body.add(kat);
      box(kat, .032, .72, .012, M({ color: 0xd8dce6, metalness: .9, roughness: .2 }), 0, .26, 0); caps(kat, .026, .026, .2, dark, 0, -.22, 0); torus(kat, .045, .013, acc, 0, -.09, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) { dome(body, .12, sec, .35 * sx * k, 1.52, 0, 1, .7, 1, -.2 * sx); caps(body, .016, .016, .36, acc, .1 * sx, 1.36, -.2, 0, .5 * sx); }
      for (let i = 0; i < 3; i++) gem(body, .03, trim, -.1 + i * .1, 1.0, -.19, 1, 1, .3);
      pad = sec;
    } else if (ch === 'tempete') {
      ball(head, .17, mat, 0, 0, 0, 1, 1.05, 1.05);
      band(head, .184, acc, Math.PI * .38, Math.PI * .2, Math.PI * .7, 0, 0, 0, 1, 1.05, 1.05);
      band(head, .186, dark, Math.PI * .58, Math.PI * .03, Math.PI * .74, 0, 0, 0, 1, 1.05, 1.05);
      torus(head, .175, .022, sec, 0, -.08, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) {
        caps(head, .014, .02, .26, trim, .13 * sx, .3, .04); ball(head, .048, acc, .13 * sx, .46, .04);
        dome(body, .17, mat, .4 * sx * k, 1.53, 0, 1.05, .8, 1.08, -.3 * sx);
        for (let i = 0; i < 3; i++) torus(body, .1 - i * .016, .02, acc, .4 * sx * k, 1.63 + i * .042, 0, Math.PI / 2, 0, 0);
      }
      box(body, .05, .18, .02, acc, -.03, 1.5, -.222, 0, 0, -.5); box(body, .05, .18, .02, acc, .03, 1.37, -.222, 0, 0, -.5);
      add(body, lathe([[.22 * k, 1.52], [.26 * k, 1.2], [.31 * k, .9]], 20, Math.PI * .3, Math.PI * 1.4), cloth(sec), 0, 0, .06, 0, 0, 0, 1, 1, .55); // cape courte
      for (let i = 0; i < 3; i++) box(body, .025, .5, .01, acc, (i - 1) * .14, 1.18, .23 + Math.abs(i - 1) * -.02, .12);
      glove = acc;
    } else if (golem) {
      add(head, new THREE.DodecahedronGeometry(.23, 0), mat, 0, -.02, 0, .3, .5, 0, 1, .9, 1);
      for (const sx of [-1, 1]) { ball(head, .045, dark, .08 * sx, .02, -.18, 1, .7, .5); ball(head, .025, acc, .08 * sx, .02, -.2); }
      box(head, .12, .025, .02, dark, 0, -.08, -.2);
      add(head, new THREE.DodecahedronGeometry(.1, 0), sec, .1, .18, .05, .5, .2, .1); gem(head, .045, acc, -.13, .2, .06, .6, 1.5, .6, .3);
      for (const sx of [-1, 1]) {
        add(body, new THREE.DodecahedronGeometry(.21, 0), mat, .45 * sx * k, 1.6, 0, .3, .4 * sx, .2 * sx, 1.05, .85, 1);
        add(body, new THREE.DodecahedronGeometry(.12, 0), sec, .51 * sx * k, 1.81, .05, .5, .2, .3);
        gem(body, .075, acc, .48 * sx * k, 1.86, -.06, .6, 1.6, .6, .3 * sx);
      }
      box(body, .03, .3, .02, acc, .1, 1.36, -.22, 0, 0, .4); box(body, .03, .22, .02, acc, -.13, 1.42, -.22, 0, 0, -.3); box(body, .025, .16, .02, acc, -.01, 1.2, -.2, 0, 0, 1.1);
      for (let i = 0; i < 6; i++) ball(body, rand(.05, .09), M({ color: 0x4a7a3a, roughness: 1, map: fabricTex }), rand(-.22, .22), 1.57, rand(-.12, .12), 1.3, .45, 1.1);
      glove = sec; pad = sec;
    } else if (ch === 'spectre') {
      ball(head, .14, dark, 0, -.01, 0);
      { const hood = add(head, new THREE.LatheGeometry(V2([[.0, .28], [.08, .25], [.16, .16], [.2, .02], [.2, -.12], [.17, -.2]]), 24, Math.PI + .6, Math.PI * 2 - 1.2), cloth(mat), 0, 0, .03); hood.scale.set(1, 1, 1.04); }
      for (const sx of [-1, 1]) { box(head, .06, .03, .02, acc, .055 * sx, .0, -.135); }
      const cape = new THREE.Group(); cape.position.set(0, 0, .02); body.add(cape);
      for (let i = 0; i < 11; i++) { const a = Math.PI * (.08 + i * .084); const L = .9 - (i % 2) * .22; add(cape, new THREE.PlaneGeometry(.11, L), cloth(i % 2 ? sec : mat), Math.cos(a) * .26 * k, 1.52 - L / 2, Math.sin(a) * .22, .08, -a + Math.PI / 2, 0); }
      for (const sx of [-1, 1]) { dome(body, .14, mat, .36 * sx * k, 1.53, 0, 1, .75, 1, -.25 * sx); for (let i = 0; i < 3; i++) torus(body, .03, .008, trim, .3 * sx * k, 1.3 - i * .06, -.17, 0, 0, 0); }
      gem(body, .07, acc, 0, 1.45, -.225, 1, 1, .3);
      for (let i = 0; i < 6; i++) { const a = i / 6 * 6.28; gem(body, .026, acc, Math.cos(a) * .4, 1.0 + i * .12, Math.sin(a) * .34, .5, 1.2, .5); }
      pad = sec;
    } else {
      ball(head, .155, skin, 0, 0, 0, 1, 1.1, 1.05);
      add(head, new THREE.SphereGeometry(.164, 20, 10, 0, Math.PI * 2, 0, Math.PI * .4), sec, 0, .015, .012); // cheveux plaqués
      for (const sx of [-1, 1]) {
        ball(head, .026, white, .055 * sx, .02, -.14, 1, .75, .5); ball(head, .015, acc, .055 * sx, .02, -.152);
        box(head, .06, .012, .012, sec, .057 * sx, .055, -.146, 0, 0, .3 * sx); // sourcils
        cone(head, .008, .035, white, .028 * sx, -.1, -.152, Math.PI, 0); // crocs
      }
      box(head, .06, .01, .01, M({ color: 0x7a1020 }), 0, -.085, -.153);
      for (const sx of [-1, 1]) add(body, new THREE.SphereGeometry(.21, 14, 8, 0, Math.PI, 0, Math.PI / 2), cloth(sec), .12 * sx, 1.67, .07, -.5, .4 * sx, Math.PI / 2 * sx, .7, 1.15, .5); // grand col
      const prof = [[.23 * k, 1.58], [.28 * k, 1.3], [.34 * k, .9], [.38 * k, .58]];
      add(body, lathe(prof, 24, Math.PI * .12, Math.PI * .76), cloth(sec), 0, 0, .03, 0, 0, 0, 1, 1, .72);
      const inner = M({ color: S.acc, emissive: S.acc, emissiveIntensity: .35, roughness: .5 }); inner.side = THREE.BackSide;
      add(body, lathe(prof.map(([r, y]) => [r * .965, y]), 24, Math.PI * .12, Math.PI * .76), inner, 0, 0, .03, 0, 0, 0, 1, 1, .72);
      for (const sx of [-1, 1]) { dome(body, .15, mat, .38 * sx * k, 1.53, 0, 1, .75, 1.05, -.25 * sx); gem(body, .035, trim, .38 * sx * k, 1.61, -.11); }
      gem(body, .05, acc, 0, 1.55, -.17, 1, 1.3, .4); for (let i = 0; i < 3; i++) gem(body, .022, trim, 0, 1.36 - i * .06, -.215);
      glove = sec;
    }

    // ---------------- bras (capsules effilées, coude et poing ronds)
    const limb = (x, y, par) => { const o = new THREE.Group(); o.position.set(x, y, 0); (par || body).add(o); return o; };
    const armL = limb(-.4 * k, 1.53), armR = limb(.4 * k, 1.53);
    const arm = (a, isR) => {
      ball(a, .1 * g, pad, 0, -.02, 0);
      caps(a, .086 * g, .072 * g, .18, sec, 0, -.17, 0);
      ball(a, .07 * g, dark, 0, -.33, 0);
      const fore = isR ? a : limb(0, -.34, a), fy = isR ? -.34 : 0;
      caps(fore, .08 * g, .068 * g, .15, mat, 0, fy - .12, 0);
      add(fore, new THREE.CylinderGeometry(.085 * g, .078 * g, .09, 18, 1, true), cloth(dark), 0, fy - .16, 0); // brassard
      torus(fore, .08 * g, .014, acc, 0, fy - .2, 0, Math.PI / 2, 0, 0);
      box(fore, .135 * g, .125, .14 * g, glove, 0, fy - .29, -.01);
      for (let i = 0; i < 3; i++) box(fore, .03 * g, .03, .03, glove, (-.04 + i * .04) * g, fy - .35, -.06);
      caps(fore, .028, .026, .04, glove, .07 * g, fy - .27, -.05, 0, -.6);
      return fore;
    };
    const foreL = arm(armL, false); arm(armR, true);
    // ---------------- jambes
    const legL = limb(-.12 * k, .9), legR = limb(.12 * k, .9);
    const shin = [];
    for (const L of [legL, legR]) {
      caps(L, .112 * g, .088 * g, .27, ch === 'givre' ? mat : sec, 0, -.2, 0);
      box(L, .09 * g, .12, .06, dark, .07 * g, -.17, -.02, 0, .3, 0); // poche
      const kn = limb(0, -.44, L);
      dome(kn, .085 * g, slim ? sec : mat, 0, 0, -.03, 1, 1, .9, 0, Math.PI * .6);
      ball(kn, .078 * g, dark, 0, 0, 0);
      caps(kn, .088 * g, .07 * g, .2, ch === 'givre' ? sec : mat, 0, -.17, 0);
      torus(kn, .076 * g, .016, acc, 0, -.1, 0, Math.PI / 2, 0, 0);
      add(kn, new THREE.CylinderGeometry(.095 * g, .085 * g, .07, 18, 1, true), cloth(dark), 0, -.27, 0); // revers de botte
      box(kn, .165 * g, .15, .23, dark, 0, -.36, -.025); // botte
      ball(kn, .082 * g, dark, 0, -.39, -.12, 1, .7, 1.25);
      box(kn, .18 * g, .045, .3, sole, 0, -.43, -.045);
      box(kn, .12 * g, .02, .04, trim, 0, -.33, -.13);
      shin.push(kn);
    }
    // ---------------- arme et bulle de bouclier (inchangées)
    const tip = new THREE.Object3D(); tip.position.set(0, -1.06, 0); armR.add(tip); armR.rotation.x = Math.PI / 2 * .95;
    const guns = {}; for (const wid of ['pistol', 'shotgun', 'sniper', 'grenade']) { const sc = wid === 'pistol' ? 1.2 : .95; const b = buildGun(wid, WMAT, { hi: false, hands: false }); b.g.rotation.x = -Math.PI / 2; b.g.position.set(0, -.7, -.02); b.g.scale.setScalar(sc); b.g.visible = wid === 'pistol'; armR.add(b.g); guns[wid] = { g: b.g, tip: -.7 + b.mz * sc }; }
    const bubble = new THREE.Mesh(new THREE.SphereGeometry(1.25, 24, 16), new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true, opacity: .18, depthWrite: false, blending: THREE.AdditiveBlending })); bubble.position.y = .95; bubble.visible = false; root.add(bubble);
    const mats = [mat, sec, acc, dark, wacc]; body.traverse(o => { if (o.material && o.material.transparent && !mats.includes(o.material) && !(o.material instanceof THREE.SpriteMaterial)) mats.push(o.material); });
    scene.add(root);
    return { root, body, head, legL, legR, shinL: shin[0], shinR: shin[1], armL, foreL, armR, tip, guns, mats, mat, acc, wacc, bubble, embers, walk: 0, char: ch };
  };
})();
