// Modèles « héros » des 7 personnages (version PC 0.7) : même style en blocs que
// le jeu, mais arrondis et bien plus détaillés (bottes, gants, ceinture,
// épaulettes, plastron, casques et visages, accessoires propres à chacun).
// Exécuté dans la portée du jeu web après tools/new_chars.js. Les noms des
// articulations (body, head, armL, foreL, armR, legL, shinL…) ne changent pas :
// le jeu Rust les anime de la même façon.
(() => {
  const RB = THREE.RoundedBoxGeometry;
  makeModel = function (ch) {
    ch = CHARS[ch] ? ch : 'pyro';
    const S = STYLE[ch], k = S.bulk;
    const root = new THREE.Group(), body = new THREE.Group(); root.add(body);
    const M = (o) => new THREE.MeshStandardMaterial(Object.assign({ transparent: true }, o));
    const mat = M({ color: S.main, roughness: S.rough, metalness: S.metal });
    const sec = M({ color: S.sec, roughness: .7, metalness: .2 });
    const acc = M({ color: S.acc, emissive: S.acc, emissiveIntensity: 1.1 });
    const dark = M({ color: 0x15131a, roughness: .7, metalness: .15 });
    const sole = M({ color: 0x0b0a0e, roughness: .9 });
    const trim = M({ color: 0x9aa0ac, roughness: .3, metalness: .85 });
    const skin = M({ color: 0xe7d6cc, roughness: .6 });
    const wacc = new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true });
    const part = (par, w, h, d, m, x, y, z, rx, ry, rz, r) => {
      const mn = Math.min(w, h, d), rad = r === undefined ? Math.min(.035, mn * .3) : r;
      const g = RB && rad > .004 && mn > .03 ? new RB(w, h, d, 2, rad) : new THREE.BoxGeometry(w, h, d);
      const b = new THREE.Mesh(g, m); b.position.set(x, y, z); b.rotation.set(rx || 0, ry || 0, rz || 0); b.castShadow = true; par.add(b); return b;
    };
    const gem = (par, s, m, x, y, z, sx, sy, sz, rz) => { const c = new THREE.Mesh(new THREE.OctahedronGeometry(s), m); c.scale.set(sx || 1, sy || 1, sz || 1); c.position.set(x, y, z); c.rotation.z = rz || 0; c.castShadow = true; par.add(c); return c; };
    const cyl = (par, r1, r2, h, m, x, y, z, rx, rz, seg) => { const c = new THREE.Mesh(new THREE.CylinderGeometry(r1, r2, h, seg || 12), m); c.position.set(x, y, z); c.rotation.set(rx || 0, 0, rz || 0); c.castShadow = true; par.add(c); return c; };
    const golem = ch === 'golem', slim = ch === 'ninja' || ch === 'spectre';
    const aw = golem ? 1.3 : 1;

    // ---------------- bassin, ceinture, torse
    part(body, .44 * k, .2, .27, sec, 0, .98, 0);
    part(body, .5 * k, .07, .3, dark, 0, 1.07, 0);
    part(body, .1, .07, .03, acc, 0, 1.07, -.16);
    part(body, .06, .05, .02, trim, 0, 1.07, -.175);
    for (const sx of [-1, 1]) part(body, .09, .1, .07, dark, .18 * sx * k, 1.02, -.13);
    part(body, .46 * k, .2, .28, sec, 0, 1.2, 0); // taille
    part(body, .6 * k, .32, .34, mat, 0, 1.41, 0); // poitrine
    part(body, .5 * k, .22, .05, ch === 'givre' || ch === 'spectre' ? sec : mat, 0, 1.43, -.18); // plastron
    for (const sx of [-1, 1]) part(body, .2 * k, .12, .03, sec, .13 * sx * k, 1.47, -.205, 0, 0, .12 * sx);
    part(body, .26, .07, .26, sec, 0, 1.58, 0); // col
    part(body, .14, .1, .14, ch === 'vampire' ? skin : sec, 0, 1.63, 0); // cou
    // dos : sac technique (sauf capes)
    if (!['spectre', 'vampire', 'givre'].includes(ch)) { part(body, .36 * k, .3, .1, dark, 0, 1.38, .21); part(body, .26 * k, .04, .02, acc, 0, 1.44, .262); }

    const head = new THREE.Group(); head.position.y = 1.78; body.add(head);
    const embers = [];
    let fist = dark, shoulder = mat;

    // ---------------- têtes et accessoires
    if (ch === 'pyro') {
      part(head, .36, .34, .36, mat, 0, 0, 0, 0, 0, 0, .06);
      part(head, .34, .1, .05, dark, 0, .02, -.18); part(head, .3, .04, .02, acc, 0, .02, -.205);
      part(head, .16, .12, .08, sec, 0, -.12, -.17); for (let i = 0; i < 3; i++) part(head, .12, .015, .02, dark, 0, -.1 - i * .03, -.215);
      for (let i = 0; i < 4; i++) part(head, .04, .1 + i * .015, .08, acc, 0, .2 + i * .01, .1 - i * .08, -.2);
      part(head, .4, .05, .4, sec, 0, -.17, 0);
      for (const sx of [-1, 1]) {
        part(body, .26, .14, .28, mat, .4 * sx * k, 1.56, 0, 0, 0, -.25 * sx); part(body, .27, .03, .29, acc, .4 * sx * k, 1.5, 0, 0, 0, -.25 * sx);
        for (let i = 0; i < 3; i++) part(body, .03, .06, .2, dark, (.36 + i * .05) * sx * k, 1.65, 0, 0, 0, -.25 * sx);
        const e = new THREE.Sprite(new THREE.SpriteMaterial({ map: flashTex, color: 0xff8a3a, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })); e.position.set(.4 * sx * k, 1.72, 0); e.scale.set(.35, .45, 1); body.add(e); embers.push(e);
      }
      // réservoirs dans le dos
      for (const sx of [-1, 1]) { cyl(body, .07, .07, .34, trim, .1 * sx, 1.38, .3); cyl(body, .075, .075, .04, acc, .1 * sx, 1.5, .3); }
      fist = acc;
    } else if (ch === 'givre') {
      part(head, .31, .32, .31, sec, 0, 0, 0, 0, 0, 0, .06);
      part(head, .42, .44, .4, mat, 0, .03, .04, 0, 0, 0, .1);
      part(head, .28, .22, .03, dark, 0, -.01, -.17);
      part(head, .07, .03, .02, acc, -.065, .01, -.188); part(head, .07, .03, .02, acc, .065, .01, -.188);
      for (let i = 0; i < 5; i++) gem(head, .05 + (i === 2 ? .03 : 0), acc, (i - 2) * .08, .3 + (i === 2 ? .06 : 0) - Math.abs(i - 2) * .02, -.02, .5, 2, .5, (i - 2) * -.25);
      part(body, .56 * k, .75, .05, mat, 0, .88, .18, .12); part(body, .5 * k, .04, .02, acc, 0, .52, .215, .12);
      part(body, .54 * k, .5, .05, mat, 0, .9, -.15, -.05);
      for (const sx of [-1, 1]) {
        part(body, .24, .12, .26, mat, .38 * sx * k, 1.56, 0);
        for (let i = 0; i < 3; i++) gem(body, .06 + i * .015, acc, .38 * sx * k + (i - 1) * .06 * sx, 1.68 + i * .03, (i - 1) * .05, .6, 1.8, .6, -.35 * sx + (i - 1) * .25);
      }
    } else if (ch === 'ninja') {
      part(head, .3, .32, .32, mat, 0, 0, 0, 0, 0, 0, .07);
      part(head, .33, .07, .34, acc, 0, .04, 0); part(head, .32, .13, .33, sec, 0, -.1, 0);
      part(head, .24, .04, .02, dark, 0, .0, -.17); part(head, .05, .02, .01, acc, -.06, .0, -.181); part(head, .05, .02, .01, acc, .06, .0, -.181);
      const scarf = new THREE.Group(); scarf.position.set(0, 1.82, .14); body.add(scarf);
      part(scarf, .08, .025, .42, acc, -.05, 0, .21); part(scarf, .07, .025, .34, acc, .05, -.02, .17, 0, .15);
      embers.scarf = scarf;
      const kat = new THREE.Group(); kat.position.set(0, 1.3, .22); kat.rotation.z = .7; body.add(kat);
      part(kat, .03, .7, .015, M({ color: 0xd8dce6, metalness: .9, roughness: .2 }), 0, .25, 0, 0, 0, 0, .005); part(kat, .05, .24, .045, dark, 0, -.22, 0); part(kat, .13, .025, .06, acc, 0, -.09, 0);
      for (const sx of [-1, 1]) { part(body, .18, .08, .2, sec, .34 * sx * k, 1.56, 0); part(body, .03, .3, .03, acc, .1 * sx, 1.35, -.2, 0, 0, .5 * sx); }
      for (let i = 0; i < 3; i++) gem(body, .035, trim, -.12 + i * .1, 1.0, -.17, 1, 1, .3);
      shoulder = sec;
    } else if (ch === 'tempete') {
      part(head, .36, .35, .36, mat, 0, 0, 0, 0, 0, 0, .07);
      part(head, .32, .1, .04, acc, 0, .02, -.18); part(head, .4, .06, .4, sec, 0, -.15, 0);
      for (const sx of [-1, 1]) {
        cyl(head, .018, .025, .3, trim, .14 * sx, .32, .05); gem(head, .045, acc, .14 * sx, .5, .05, 1, 1.4, 1);
        const coil = new THREE.Group(); coil.position.set(.4 * sx * k, 1.56, 0); body.add(coil);
        part(coil, .24, .13, .26, mat, 0, 0, 0, 0, 0, -.25 * sx);
        for (let i = 0; i < 3; i++) cyl(coil, .1 - i * .015, .1 - i * .015, .025, acc, 0, .09 + i * .045, 0);
      }
      part(body, .05, .17, .02, acc, -.03, 1.49, -.21, 0, 0, -.5); part(body, .05, .17, .02, acc, .03, 1.37, -.21, 0, 0, -.5); part(body, .1, .04, .02, acc, 0, 1.43, -.21);
      part(body, .52 * k, .55, .04, sec, 0, 1.08, .2, .1); for (let i = 0; i < 3; i++) part(body, .03, .5, .01, acc, (i - 1) * .15, 1.08, .225, .1);
      fist = acc;
    } else if (ch === 'golem') {
      part(head, .46, .4, .44, mat, 0, -.02, 0, 0, 0, 0, .08); part(head, .36, .06, .03, acc, 0, 0, -.225);
      part(head, .22, .12, .22, sec, .1, .22, .05, .3, .2, .1); part(head, .16, .1, .16, sec, -.12, .2, -.02, -.2, .4, -.2);
      gem(head, .05, acc, -.16, .27, .08, .6, 1.5, .6, .3);
      for (const sx of [-1, 1]) {
        part(body, .38, .32, .38, mat, .44 * sx * k, 1.6, 0, .3, .4 * sx, .2 * sx, .08); part(body, .24, .2, .24, sec, .5 * sx * k, 1.8, .05, .5, .2, .3, .06);
        gem(body, .07, acc, .48 * sx * k, 1.86, -.05, .6, 1.6, .6, .3 * sx);
      }
      part(body, .03, .3, .02, acc, .1, 1.38, -.2, 0, 0, .4); part(body, .03, .22, .02, acc, -.13, 1.42, -.2, 0, 0, -.3); part(body, .03, .18, .02, acc, -.02, 1.24, -.2, 0, 0, 1.1);
      for (let i = 0; i < 4; i++) part(body, rand(.1, .18), .04, rand(.08, .14), M({ color: 0x4a7a3a, roughness: 1 }), rand(-.2, .2), 1.58, rand(-.1, .1));
      fist = sec; shoulder = sec;
    } else if (ch === 'spectre') {
      part(head, .3, .32, .3, dark, 0, 0, 0);
      part(head, .42, .44, .4, mat, 0, .04, .05, 0, 0, 0, .1); part(head, .36, .12, .32, mat, 0, .2, .03); part(head, .2, .1, .2, mat, 0, .26, .12, -.5);
      part(head, .07, .035, .02, acc, -.065, .01, -.158); part(head, .07, .035, .02, acc, .065, .01, -.158);
      for (let i = 0; i < 7; i++) part(body, .1 * k, .85 - (i % 2) * .18, .025, i % 2 ? sec : mat, (i - 3) * .085 * k, 1.02 - (i % 2) * .09, .21, .1 + (i % 2) * .08, 0, (i - 3) * .04);
      for (const sx of [-1, 1]) part(body, .22, .1, .26, mat, .36 * sx * k, 1.56, 0, 0, 0, -.2 * sx);
      gem(body, .07, acc, 0, 1.45, -.21, 1, 1, .3);
      for (let i = 0; i < 6; i++) { const a = i / 6 * 6.28; gem(body, .025, acc, Math.cos(a) * .36, 1.0 + i * .12, Math.sin(a) * .3, .5, 1.2, .5); }
      for (let i = 0; i < 4; i++) part(body, .025, .025, .06, trim, -.15 + i * .1, 1.08, -.165);
      shoulder = sec;
    } else {
      part(head, .32, .34, .32, skin, 0, 0, 0, 0, 0, 0, .06);
      part(head, .34, .1, .35, sec, 0, .17, .01); part(head, .34, .16, .08, sec, 0, .08, .15); part(head, .08, .06, .02, sec, 0, .14, -.165);
      part(head, .07, .03, .02, acc, -.07, .02, -.165); part(head, .07, .03, .02, acc, .07, .02, -.165);
      part(head, .02, .05, .02, M({ color: 0xffffff }), -.04, -.12, -.165); part(head, .02, .05, .02, M({ color: 0xffffff }), .04, -.12, -.165);
      for (const sx of [-1, 1]) part(body, .22, .34, .04, sec, .2 * sx, 1.8, .1, -.25, .5 * sx, 0);
      part(body, .64 * k, 1.0, .04, sec, 0, 1.0, .21, .14); part(body, .6 * k, .95, .02, acc, 0, 1.01, .188, .14);
      for (const sx of [-1, 1]) { part(body, .24, .1, .26, mat, .38 * sx * k, 1.56, 0); gem(body, .04, trim, .38 * sx * k, 1.62, -.1); }
      part(body, .1, .1, .02, acc, 0, 1.47, -.21, 0, 0, Math.PI / 4); for (let i = 0; i < 3; i++) gem(body, .025, trim, 0, 1.38 - i * .06, -.205);
      fist = sec;
    }

    // ---------------- bras
    const limb = (x, y, par) => { const g = new THREE.Group(); g.position.set(x, y, 0); (par || body).add(g); return g; };
    const armL = limb(-.39 * k, 1.53), armR = limb(.39 * k, 1.53);
    const arm = (a, isR) => {
      part(a, .17 * aw, .14, .19 * aw, shoulder, 0, -.03, 0);
      part(a, .14 * aw, .26, .15 * aw, sec, 0, -.18, 0);
      part(a, .12 * aw, .07, .13 * aw, dark, 0, -.33, 0);
      const fore = isR ? a : limb(0, -.34, a), fy = isR ? -.34 : 0;
      part(fore, .14 * aw, .24, .15 * aw, mat, 0, fy - .12, 0);
      part(fore, .145 * aw, .04, .155 * aw, acc, 0, fy - .2, 0);
      part(fore, .15 * aw, .1, .16 * aw, fist, 0, fy - .29, 0);
      part(fore, .12 * aw, .05, .06, fist, 0, fy - .33, -.05);
      return fore;
    };
    const foreL = arm(armL, false); arm(armR, true);
    // ---------------- jambes
    const legL = limb(-.12 * k, .9), legR = limb(.12 * k, .9);
    const shin = [];
    for (const L of [legL, legR]) {
      part(L, .17 * aw, .42, .19 * aw, ch === 'givre' ? mat : sec, 0, -.21, 0);
      part(L, .175 * aw, .05, .195 * aw, dark, 0, -.05, 0);
      const kn = limb(0, -.44, L);
      part(kn, .16 * aw, .09, .07, slim ? sec : trim, 0, 0, -.09, 0, 0, 0, .02);
      part(kn, .15 * aw, .3, .17 * aw, ch === 'givre' ? sec : mat, 0, -.17, 0);
      part(kn, .17 * aw, .14, .22, dark, 0, -.36, -.02); // botte
      part(kn, .18 * aw, .04, .27, sole, 0, -.44, -.04);
      part(kn, .15 * aw, .06, .06, ch === 'golem' ? sec : trim, 0, -.38, -.13);
      part(kn, .155 * aw, .03, .02, acc, 0, -.1, -.09);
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
