// Modèles « organiques » des 7 personnages (version PC 0.8) : fini les boîtes,
// le corps est fait de capsules effilées, de sphères et de plaques courbes
// (torse sculpté, articulations rondes, mains et bottes dessinées).
// Exécuté dans la portée du jeu web après tools/new_chars.js. Les articulations
// gardent leurs noms et leurs positions (body, head, armL, foreL, armR, legL,
// shinL…) : le jeu Rust les anime comme avant.
(() => {
  const RB = THREE.RoundedBoxGeometry;
  // capsule effilée (rayon en haut rt, en bas rb, longueur droite h), axe Y
  function capsule(rt, rb, h, seg) {
    const pts = [], n = 8;
    for (let i = 0; i <= n; i++) { const a = -Math.PI / 2 + (i / n) * Math.PI / 2; pts.push(new THREE.Vector2(Math.cos(a) * rb, -h / 2 + Math.sin(a) * rb)); }
    for (let i = 0; i <= n; i++) { const a = (i / n) * Math.PI / 2; pts.push(new THREE.Vector2(Math.cos(a) * rt, h / 2 + Math.sin(a) * rt)); }
    pts[0].x = 0.0001; pts[pts.length - 1].x = 0.0001;
    return new THREE.LatheGeometry(pts, seg || 14);
  }
  // profil tourné quelconque (liste [rayon, y])
  const lathe = (prof, seg) => new THREE.LatheGeometry(prof.map(([r, y]) => new THREE.Vector2(Math.max(r, .0001), y)), seg || 18);

  makeModel = function (ch) {
    ch = CHARS[ch] ? ch : 'pyro';
    const S = STYLE[ch], k = S.bulk;
    const root = new THREE.Group(), body = new THREE.Group(); root.add(body);
    const M = (o) => new THREE.MeshStandardMaterial(Object.assign({ transparent: true }, o));
    const mat = M({ color: S.main, roughness: S.rough, metalness: S.metal });
    const sec = M({ color: S.sec, roughness: .65, metalness: .2 });
    const acc = M({ color: S.acc, emissive: S.acc, emissiveIntensity: 1.1 });
    const dark = M({ color: 0x17151c, roughness: .65, metalness: .15 });
    const sole = M({ color: 0x0b0a0e, roughness: .9 });
    const trim = M({ color: 0x9aa0ac, roughness: .3, metalness: .85 });
    const skin = M({ color: 0xe7d6cc, roughness: .55 });
    const wacc = new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true });
    const add = (par, geo, m, x, y, z, rx, ry, rz, sx, sy, sz) => { const o = new THREE.Mesh(geo, m); o.position.set(x || 0, y || 0, z || 0); o.rotation.set(rx || 0, ry || 0, rz || 0); o.scale.set(sx || 1, sy || sx || 1, sz || sx || 1); o.castShadow = true; par.add(o); return o; };
    const ball = (par, r, m, x, y, z, sx, sy, sz) => add(par, new THREE.SphereGeometry(r, 16, 12), m, x, y, z, 0, 0, 0, sx, sy, sz);
    const caps = (par, rt, rb, h, m, x, y, z, rx, rz) => add(par, capsule(rt, rb, h), m, x, y, z, rx, 0, rz);
    const box = (par, w, h, d, m, x, y, z, rx, ry, rz) => add(par, RB ? new RB(w, h, d, 3, Math.min(w, h, d) * .45) : new THREE.BoxGeometry(w, h, d), m, x, y, z, rx, ry, rz);
    const torus = (par, r, t, m, x, y, z, rx, ry, rz, arc) => add(par, new THREE.TorusGeometry(r, t, 8, 24, arc || Math.PI * 2), m, x, y, z, rx, ry, rz);
    const gem = (par, s, m, x, y, z, sx, sy, sz, rz) => add(par, new THREE.OctahedronGeometry(s), m, x, y, z, 0, 0, rz, sx, sy, sz);
    const cone = (par, r, h, m, x, y, z, rx, rz) => add(par, new THREE.ConeGeometry(r, h, 12), m, x, y, z, rx, 0, rz);
    // dôme (épaulettes, casques) : morceau de sphère
    const dome = (par, r, m, x, y, z, sx, sy, sz, rz, cut) => add(par, new THREE.SphereGeometry(r, 16, 10, 0, Math.PI * 2, 0, cut || Math.PI / 2), m, x, y, z, 0, 0, rz, sx, sy, sz);
    const golem = ch === 'golem', slim = ch === 'ninja' || ch === 'spectre', caped = ['givre', 'spectre', 'vampire'].includes(ch);
    const g = golem ? 1.35 : 1;

    // ---------------- torse sculpté
    ball(body, .18, sec, 0, .97, 0, 1.4 * k, .9, 1.05); // bassin
    torus(body, .2 * k, .03, dark, 0, 1.06, 0, Math.PI / 2, 0, 0); // ceinture
    box(body, .1, .07, .04, acc, 0, 1.06, -.19);
    add(body, lathe([[.17 * k, 1.08], [.16 * k, 1.16], [.19 * k, 1.26], [.25 * k, 1.38], [.27 * k, 1.47], [.22 * k, 1.56], [.1, 1.6]], 20), mat, 0, 0, 0, 0, 0, 0, 1, 1, .72);
    // plastron courbe et pectoraux
    add(body, new THREE.SphereGeometry(.25 * k, 18, 10, Math.PI * 1.15, Math.PI * .7, Math.PI * .3, Math.PI * .35), caped && ch !== 'vampire' ? sec : sec, 0, 1.36, .01, 0, 0, 0, 1, 1.15, .82);
    box(body, .1, .1, .03, acc, 0, 1.44, -.205);
    caps(body, .06, .065, .05, ch === 'vampire' ? skin : sec, 0, 1.64, 0); // cou
    torus(body, .1, .03, sec, 0, 1.6, 0, Math.PI / 2, 0, 0); // col
    if (!caped) { box(body, .32 * k, .32, .12, dark, 0, 1.36, .19); box(body, .24 * k, .04, .02, acc, 0, 1.42, .255); }

    const head = new THREE.Group(); head.position.y = 1.8; body.add(head);
    const embers = [];
    let glove = dark, pad = mat;

    if (ch === 'pyro') {
      ball(head, .17, mat, 0, 0, 0, 1, 1.05, 1.05);
      add(head, new THREE.SphereGeometry(.184, 18, 6, Math.PI * 1.18, Math.PI * .64, Math.PI * .42, Math.PI * .16), acc, 0, 0, 0); // visière
      box(head, .13, .09, .08, sec, 0, -.11, -.13); for (let i = 0; i < 3; i++) box(head, .1, .012, .01, dark, 0, -.085 - i * .025, -.172);
      for (let i = 0; i < 4; i++) cone(head, .03, .13 + i * .02, acc, 0, .17 + i * .01, .09 - i * .07, -.35 - i * .1, 0);
      torus(head, .17, .02, sec, 0, -.07, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) {
        dome(body, .15, mat, .38 * sx * k, 1.52, 0, 1.05, .8, 1.05, -.3 * sx); torus(body, .145, .012, acc, .38 * sx * k, 1.52, 0, Math.PI / 2, 0, 0);
        const e = new THREE.Sprite(new THREE.SpriteMaterial({ map: flashTex, color: 0xff8a3a, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })); e.position.set(.38 * sx * k, 1.7, 0); e.scale.set(.35, .45, 1); body.add(e); embers.push(e);
        caps(body, .06, .06, .26, trim, .1 * sx, 1.38, .3); ball(body, .062, acc, .1 * sx, 1.55, .3, 1, .5, 1);
      }
      glove = acc;
    } else if (ch === 'givre') {
      ball(head, .15, sec, 0, -.01, 0);
      dome(head, .2, mat, 0, -.06, .02, 1, 1.25, 1.08, 0, Math.PI * .62); // capuche
      ball(head, .12, dark, 0, -.02, -.07, 1, 1, .6);
      for (const sx of [-1, 1]) box(head, .06, .025, .02, acc, .05 * sx, -.01, -.143);
      for (let i = 0; i < 5; i++) gem(head, .045 + (i === 2 ? .03 : 0), acc, (i - 2) * .075, .2 + (i === 2 ? .06 : 0) - Math.abs(i - 2) * .02, .01, .5, 2, .5, (i - 2) * -.25);
      add(body, lathe([[.2 * k, 1.12], [.25 * k, .9], [.31 * k, .62], [.33 * k, .55]], 20), mat, 0, 0, .02, 0, 0, 0, 1, 1, .85); // manteau
      torus(body, .325 * k, .012, acc, 0, .56, .02, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) { dome(body, .14, mat, .37 * sx * k, 1.52, 0, 1, .7, 1, -.25 * sx); for (let i = 0; i < 3; i++) gem(body, .055 + i * .015, acc, .37 * sx * k + (i - 1) * .06 * sx, 1.62 + i * .03, (i - 1) * .05, .6, 1.8, .6, -.35 * sx + (i - 1) * .25); }
    } else if (ch === 'ninja') {
      ball(head, .155, mat, 0, 0, 0, 1, 1.06, 1.06);
      torus(head, .16, .025, acc, 0, .04, 0, Math.PI / 2, 0, 0);
      add(head, new THREE.SphereGeometry(.16, 16, 8, 0, Math.PI * 2, Math.PI * .55, Math.PI * .45), sec, 0, 0, 0); // masque
      for (const sx of [-1, 1]) box(head, .05, .02, .02, acc, .055 * sx, .0, -.152);
      const scarf = new THREE.Group(); scarf.position.set(0, 1.84, .14); body.add(scarf);
      box(scarf, .08, .02, .42, acc, -.05, 0, .21); box(scarf, .07, .02, .34, acc, .05, -.02, .17, 0, .15);
      embers.scarf = scarf;
      const kat = new THREE.Group(); kat.position.set(0, 1.3, .22); kat.rotation.z = .7; body.add(kat);
      box(kat, .03, .7, .012, M({ color: 0xd8dce6, metalness: .9, roughness: .2 }), 0, .25, 0); caps(kat, .025, .025, .2, dark, 0, -.22, 0); torus(kat, .04, .012, acc, 0, -.09, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) { dome(body, .11, sec, .34 * sx * k, 1.52, 0, 1, .7, 1, -.2 * sx); caps(body, .015, .015, .34, acc, .1 * sx, 1.36, -.19, 0, .5 * sx); }
      pad = sec;
    } else if (ch === 'tempete') {
      ball(head, .17, mat, 0, 0, 0, 1, 1.05, 1.05);
      add(head, new THREE.SphereGeometry(.184, 18, 6, Math.PI * 1.15, Math.PI * .7, Math.PI * .38, Math.PI * .2), acc, 0, 0, 0);
      torus(head, .17, .02, sec, 0, -.08, 0, Math.PI / 2, 0, 0);
      for (const sx of [-1, 1]) {
        caps(head, .014, .02, .26, trim, .13 * sx, .3, .04); ball(head, .045, acc, .13 * sx, .46, .04);
        dome(body, .15, mat, .38 * sx * k, 1.52, 0, 1.05, .8, 1.05, -.3 * sx);
        for (let i = 0; i < 3; i++) torus(body, .09 - i * .015, .018, acc, .38 * sx * k, 1.62 + i * .04, 0, Math.PI / 2, 0, 0);
      }
      box(body, .05, .17, .02, acc, -.03, 1.49, -.215, 0, 0, -.5); box(body, .05, .17, .02, acc, .03, 1.37, -.215, 0, 0, -.5);
      add(body, lathe([[.2 * k, 1.5], [.24 * k, 1.2], [.28 * k, .95]], 16), sec, 0, 0, .06, 0, 0, 0, 1, 1, .5); // cape courte
      glove = acc;
    } else if (ch === 'golem') {
      add(head, new THREE.DodecahedronGeometry(.23, 0), mat, 0, -.02, 0, .3, .5, 0, 1, .9, 1);
      box(head, .26, .045, .03, acc, 0, 0, -.2);
      add(head, new THREE.DodecahedronGeometry(.1, 0), sec, .1, .18, .05, .5, .2, .1); gem(head, .045, acc, -.13, .2, .06, .6, 1.5, .6, .3);
      for (const sx of [-1, 1]) {
        add(body, new THREE.DodecahedronGeometry(.2, 0), mat, .44 * sx * k, 1.6, 0, .3, .4 * sx, .2 * sx, 1.05, .85, 1);
        add(body, new THREE.DodecahedronGeometry(.11, 0), sec, .5 * sx * k, 1.8, .05, .5, .2, .3);
        gem(body, .07, acc, .47 * sx * k, 1.85, -.06, .6, 1.6, .6, .3 * sx);
      }
      box(body, .03, .3, .02, acc, .1, 1.36, -.2, 0, 0, .4); box(body, .03, .22, .02, acc, -.13, 1.42, -.2, 0, 0, -.3);
      for (let i = 0; i < 5; i++) ball(body, rand(.05, .09), M({ color: 0x4a7a3a, roughness: 1 }), rand(-.2, .2), 1.56, rand(-.1, .1), 1.3, .45, 1.1);
      glove = sec; pad = sec;
    } else if (ch === 'spectre') {
      ball(head, .14, dark, 0, -.01, 0);
      { const hood = add(head, new THREE.LatheGeometry([[.0, .28], [.08, .25], [.16, .16], [.2, .02], [.2, -.12], [.17, -.2]].map(([r, y]) => new THREE.Vector2(Math.max(r, .0001), y)), 18, Math.PI + .6, Math.PI * 2 - 1.2), mat.clone(), 0, 0, .03); hood.material.side = THREE.DoubleSide; } // capuche ouverte devant
      for (const sx of [-1, 1]) box(head, .06, .03, .02, acc, .055 * sx, .0, -.135);
      // cape en lambeaux
      const cape = new THREE.Group(); cape.position.set(0, 0, .02); body.add(cape);
      for (let i = 0; i < 9; i++) { const a = Math.PI * (.12 + i * .095); const L = .85 - (i % 2) * .2; add(cape, new THREE.PlaneGeometry(.12, L), i % 2 ? sec : mat, Math.cos(a) * .24 * k, 1.5 - L / 2, Math.sin(a) * .2, .08, -a + Math.PI / 2, 0).material.side = THREE.DoubleSide; }
      for (const sx of [-1, 1]) dome(body, .13, mat, .35 * sx * k, 1.52, 0, 1, .75, 1, -.25 * sx);
      gem(body, .065, acc, 0, 1.45, -.215, 1, 1, .3);
      for (let i = 0; i < 6; i++) { const a = i / 6 * 6.28; gem(body, .025, acc, Math.cos(a) * .38, 1.0 + i * .12, Math.sin(a) * .32, .5, 1.2, .5); }
      pad = sec;
    } else {
      ball(head, .155, skin, 0, 0, 0, 1, 1.08, 1.05);
      add(head, new THREE.SphereGeometry(.163, 16, 8, 0, Math.PI * 2, 0, Math.PI * .42), sec, 0, .01, .01); // cheveux
      cone(head, .04, .08, sec, 0, .08, -.16, -1.2, 0);
      for (const sx of [-1, 1]) box(head, .05, .022, .02, acc, .055 * sx, .02, -.155);
      for (const sx of [-1, 1]) cone(head, .008, .04, M({ color: 0xffffff }), .03 * sx, -.1, -.15, Math.PI, 0);
      for (const sx of [-1, 1]) add(body, new THREE.SphereGeometry(.2, 12, 8, 0, Math.PI, 0, Math.PI / 2), sec, .12 * sx, 1.66, .08, -.5, .4 * sx, Math.PI / 2 * sx, .7, 1.1, .5).material.side = THREE.DoubleSide; // grand col
      const capeG = lathe([[.22 * k, 1.58], [.27 * k, 1.3], [.33 * k, .9], [.36 * k, .62]], 20);
      const c1 = add(body, new THREE.LatheGeometry(capeG.parameters.points, 20, Math.PI * .1, Math.PI * .8), sec, 0, 0, .03, 0, 0, 0, 1, 1, .7); c1.material = sec.clone(); c1.material.side = THREE.DoubleSide;
      const c2 = add(body, new THREE.LatheGeometry(capeG.parameters.points.map(p => new THREE.Vector2(p.x * .97, p.y)), 20, Math.PI * .1, Math.PI * .8), acc, 0, 0, .03, 0, 0, 0, 1, 1, .7); c2.material = acc.clone(); c2.material.side = THREE.BackSide;
      for (const sx of [-1, 1]) { dome(body, .14, mat, .37 * sx * k, 1.52, 0, 1, .75, 1, -.25 * sx); gem(body, .035, trim, .37 * sx * k, 1.6, -.1); }
      glove = sec;
    }

    // ---------------- bras (capsules effilées, coude et poing ronds)
    const limb = (x, y, par) => { const o = new THREE.Group(); o.position.set(x, y, 0); (par || body).add(o); return o; };
    const armL = limb(-.39 * k, 1.53), armR = limb(.39 * k, 1.53);
    const arm = (a, isR) => {
      ball(a, .095 * g, pad, 0, -.02, 0);
      caps(a, .082 * g, .07 * g, .18, sec, 0, -.17, 0);
      ball(a, .068 * g, dark, 0, -.33, 0);
      const fore = isR ? a : limb(0, -.34, a), fy = isR ? -.34 : 0;
      caps(fore, .076 * g, .064 * g, .15, mat, 0, fy - .12, 0);
      torus(fore, .07 * g, .016, acc, 0, fy - .2, 0, Math.PI / 2, 0, 0);
      box(fore, .125 * g, .12, .13 * g, glove, 0, fy - .29, -.01);
      caps(fore, .026, .024, .04, glove, .065 * g, fy - .27, -.05, 0, -.6);
      return fore;
    };
    const foreL = arm(armL, false); arm(armR, true);
    // ---------------- jambes
    const legL = limb(-.12 * k, .9), legR = limb(.12 * k, .9);
    const shin = [];
    for (const L of [legL, legR]) {
      caps(L, .108 * g, .086 * g, .27, ch === 'givre' ? mat : sec, 0, -.2, 0);
      const kn = limb(0, -.44, L);
      ball(kn, .082 * g, slim ? sec : trim, 0, 0, -.02, 1, 1, .9);
      caps(kn, .086 * g, .068 * g, .2, ch === 'givre' ? sec : mat, 0, -.17, 0);
      torus(kn, .074 * g, .016, acc, 0, -.1, 0, Math.PI / 2, 0, 0);
      box(kn, .16 * g, .15, .22, dark, 0, -.36, -.02); // botte
      ball(kn, .08 * g, dark, 0, -.39, -.11, 1, .7, 1.2);
      box(kn, .17 * g, .045, .29, sole, 0, -.43, -.04);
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
