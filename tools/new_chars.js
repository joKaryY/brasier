// Nouveaux personnages (version PC) : Tempête, Golem, Spectre, Vampire.
// Exécuté dans la portée du jeu web par tools/export_web.js (EXTRA_JS), avec
// CHAR_LIST=tempete,golem,spectre,vampire. Même construction en blocs que les
// personnages d'origine (makeModel), avec une tête et des accessoires propres.
(() => {
  Object.assign(CHARS, {
    tempete: { name: 'Tempête', color: 0xffe14a, hp: 95, speed: 7.8, abil: 'Arc électrique', abilCd: 6, ult: 'Orage' },
    golem: { name: 'Golem', color: 0x5dff9a, hp: 150, speed: 6.5, abil: 'Charge', abilCd: 7, ult: 'Séisme' },
    spectre: { name: 'Spectre', color: 0x9dffe6, hp: 85, speed: 8.1, abil: 'Passe-ombre', abilCd: 5, ult: 'Forme spectrale' },
    vampire: { name: 'Vampire', color: 0xff2a4a, hp: 100, speed: 7.6, abil: 'Morsure', abilCd: 5, ult: 'Nuée' },
  });
  Object.assign(STYLE, {
    tempete: { main: 0x27324d, sec: 0x141826, acc: 0xffe14a, metal: .5, rough: .4, bulk: 1.0 },
    golem: { main: 0x6d655c, sec: 0x3b3631, acc: 0x5dff9a, metal: .05, rough: .95, bulk: 1.28 },
    spectre: { main: 0xa9b3c7, sec: 0x343a4d, acc: 0x9dffe6, metal: .1, rough: .6, bulk: .94 },
    vampire: { main: 0x3a0e18, sec: 0x0f0a0e, acc: 0xff2a4a, metal: .25, rough: .5, bulk: 1.0 },
  });
  const orig = makeModel;
  makeModel = function (ch) {
    if (!['tempete', 'golem', 'spectre', 'vampire'].includes(ch)) return orig(ch);
    const S = STYLE[ch], k = S.bulk;
    const root = new THREE.Group(), body = new THREE.Group(); root.add(body);
    const mat = new THREE.MeshStandardMaterial({ color: S.main, roughness: S.rough, metalness: S.metal, transparent: true });
    const sec = new THREE.MeshStandardMaterial({ color: S.sec, roughness: .7, metalness: .2, transparent: true });
    const acc = new THREE.MeshStandardMaterial({ color: S.acc, emissive: S.acc, emissiveIntensity: .75, transparent: true });
    const dark = new THREE.MeshStandardMaterial({ color: 0x121115, roughness: .75, transparent: true });
    const wacc = new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true });
    const skin = new THREE.MeshStandardMaterial({ color: 0xe6d9d2, roughness: .6, transparent: true });
    const part = (par, w, h, d, m, x, y, z, rx, ry, rz) => { const b = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), m); b.position.set(x, y, z); b.rotation.set(rx || 0, ry || 0, rz || 0); b.castShadow = true; par.add(b); return b; };
    // bassin, torse, ceinture
    part(body, .44 * k, .2, .27, sec, 0, .98, 0);
    part(body, .58 * k, .5, .32, mat, 0, 1.27, 0);
    part(body, .5 * k, .28, .05, mat, 0, 1.32, -.17);
    part(body, .5 * k, .06, .29, dark, 0, 1.06, 0); part(body, .08, .05, .02, acc, 0, 1.06, -.15);
    part(body, .15, .08, .15, sec, 0, 1.55, 0);
    const head = new THREE.Group(); head.position.y = 1.7; body.add(head);
    const embers = [];
    let fist = dark;
    if (ch === 'tempete') {
      // casque à paratonnerres, visière jaune, bobines aux épaules, éclair sur le torse
      part(head, .36, .36, .36, mat, 0, 0, 0); part(head, .3, .08, .03, acc, 0, .02, -.185); part(head, .4, .07, .4, sec, 0, -.15, 0);
      for (const sx of [-1, 1]) {
        part(head, .035, .26, .035, sec, .14 * sx, .3, .05); part(head, .07, .07, .07, acc, .14 * sx, .45, .05);
        const coil = new THREE.Group(); coil.position.set(.38 * sx * k, 1.5, 0); body.add(coil);
        part(coil, .22, .12, .24, mat, 0, 0, 0, 0, 0, -.25 * sx);
        for (let i = 0; i < 3; i++) part(coil, .2 - i * .03, .025, .2 - i * .03, acc, 0, .08 + i * .05, 0);
      }
      part(body, .05, .16, .02, acc, -.03, 1.36, -.198, 0, 0, -.5); part(body, .05, .16, .02, acc, .03, 1.24, -.198, 0, 0, -.5); part(body, .1, .04, .02, acc, 0, 1.3, -.198);
      fist = acc;
    } else if (ch === 'golem') {
      // colosse de roche : grosse tête, rochers aux épaules, fissures lumineuses vertes
      part(head, .44, .38, .42, mat, 0, -.02, 0); part(head, .34, .05, .03, acc, 0, .0, -.215); part(head, .2, .1, .2, sec, .1, .2, .05, .3, .2, .1);
      for (const sx of [-1, 1]) {
        part(body, .34, .3, .34, mat, .42 * sx * k, 1.52, 0, .3, .4 * sx, .2 * sx); part(body, .22, .18, .22, sec, .48 * sx * k, 1.72, .05, .5, .2, .3);
      }
      part(body, .03, .28, .02, acc, .1, 1.25, -.185, 0, 0, .4); part(body, .03, .2, .02, acc, -.13, 1.3, -.185, 0, 0, -.3); part(body, .03, .16, .02, acc, -.02, 1.12, -.185, 0, 0, 1.1);
      fist = sec;
    } else if (ch === 'spectre') {
      // capuche, visage sombre aux yeux lumineux, cape en lambeaux
      part(head, .3, .32, .3, dark, 0, 0, 0); part(head, .4, .42, .38, mat, 0, .04, .04); part(head, .34, .1, .3, mat, 0, .2, .02);
      part(head, .07, .03, .02, acc, -.065, .01, -.158); part(head, .07, .03, .02, acc, .065, .01, -.158);
      for (let i = 0; i < 5; i++) part(body, .12 * k, .75 - (i % 2) * .15, .03, i % 2 ? sec : mat, (i - 2) * .11 * k, .95 - (i % 2) * .07, .2, .1 + (i % 2) * .08, 0, (i - 2) * .05);
      for (const sx of [-1, 1]) part(body, .2, .09, .24, mat, .35 * sx * k, 1.5, 0, 0, 0, -.2 * sx);
      part(body, .12, .12, .02, acc, 0, 1.33, -.198, 0, 0, Math.PI / 4);
    } else {
      // vampire : visage pâle, cheveux plaqués, grand col, cape rouge et noire
      part(head, .32, .34, .32, skin, 0, 0, 0); part(head, .34, .1, .35, sec, 0, .17, .01); part(head, .34, .16, .08, sec, 0, .08, .14);
      part(head, .07, .03, .02, acc, -.07, .02, -.165); part(head, .07, .03, .02, acc, .07, .02, -.165);
      part(head, .02, .05, .02, skin, -.04, -.12, -.165); part(head, .02, .05, .02, skin, .04, -.12, -.165);
      for (const sx of [-1, 1]) part(body, .2, .3, .04, sec, .2 * sx, 1.7, .1, -.25, .5 * sx, 0);
      part(body, .62 * k, .95, .04, sec, 0, .95, .2, .14); part(body, .58 * k, .9, .02, acc, 0, .96, .175, .14);
      for (const sx of [-1, 1]) part(body, .22, .1, .26, mat, .37 * sx * k, 1.5, 0);
      part(body, .1, .1, .02, acc, 0, 1.36, -.198);
      fist = sec;
    }
    // bras
    const limb = (x, y, par) => { const g = new THREE.Group(); g.position.set(x, y, 0); (par || body).add(g); return g; };
    const armL = limb(-.38 * k, 1.44), armR = limb(.38 * k, 1.44);
    const aw = ch === 'golem' ? 1.35 : 1;
    part(armL, .15 * aw, .32, .16 * aw, mat, 0, -.16, 0); const foreL = limb(0, -.32, armL); part(foreL, .13 * aw, .28, .14 * aw, sec, 0, -.14, 0); part(foreL, .15 * aw, .1, .16 * aw, fist, 0, -.31, 0);
    part(armR, .15 * aw, .32, .16 * aw, mat, 0, -.16, 0); part(armR, .13 * aw, .28, .14 * aw, sec, 0, -.46, 0); part(armR, .15 * aw, .1, .16 * aw, fist, 0, -.63, 0);
    // jambes
    const legL = limb(-.12 * k, .9), legR = limb(.12 * k, .9);
    const shin = [];
    for (const L of [legL, legR]) {
      part(L, .17 * aw, .44, .19 * aw, sec, 0, -.22, 0); const kn = limb(0, -.44, L);
      part(kn, .15 * aw, .36, .17 * aw, mat, 0, -.18, 0); part(kn, .17 * aw, .1, .27, dark, 0, -.41, -.04);
      part(kn, .155 * aw, .05, .02, acc, 0, -.06, -.09 * aw); shin.push(kn);
    }
    // arme
    const tip = new THREE.Object3D(); tip.position.set(0, -1.06, 0); armR.add(tip); armR.rotation.x = Math.PI / 2 * .95;
    const guns = {}; for (const wid of ['pistol', 'shotgun', 'sniper', 'grenade']) { const sc = wid === 'pistol' ? 1.2 : .95; const b = buildGun(wid, WMAT, { hi: false, hands: false }); b.g.rotation.x = -Math.PI / 2; b.g.position.set(0, -.7, -.02); b.g.scale.setScalar(sc); b.g.visible = wid === 'pistol'; armR.add(b.g); guns[wid] = { g: b.g, tip: -.7 + b.mz * sc }; }
    const bubble = new THREE.Mesh(new THREE.SphereGeometry(1.25, 24, 16), new THREE.MeshBasicMaterial({ color: 0x3fe0ff, transparent: true, opacity: .18, depthWrite: false, blending: THREE.AdditiveBlending })); bubble.position.y = .95; bubble.visible = false; root.add(bubble);
    const mats = [mat, sec, acc, dark, wacc]; body.traverse(o => { if (o.material && o.material.transparent && !mats.includes(o.material) && !(o.material instanceof THREE.SpriteMaterial)) mats.push(o.material); });
    scene.add(root);
    return { root, body, head, legL, legR, shinL: shin[0], shinR: shin[1], armL, foreL, armR, tip, guns, mats, mat, acc, wacc, bubble, embers, walk: 0, char: ch };
  };
})();
