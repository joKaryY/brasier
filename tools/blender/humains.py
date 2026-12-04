# Personnages humains stylisés de Brasier : corps MakeHuman (CC0) + morphologies,
# tête un peu plus grande (style héros), peau, yeux, cheveux, vêtements ajustés
# aux couleurs de chaque personnage, et accessoires de leurs pouvoirs.
#   blender -b -P humains.py -- <sortie.png> <perso|lineup> [échantillons]
# Données MakeHuman : paquet npm makehuman-data (variable MHDATA).
import bpy, json, math, os, sys
import numpy as np
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
OUT, MODE = argv[0], argv[1]
SAMPLES = int(argv[2]) if len(argv) > 2 else 64
MH = os.environ.get("MHDATA", "/tmp/claude-0/-home-user/25710236-53ac-51dd-a4d3-5ce24b0f422b/scratchpad/mhdata/pkg/package")
DATA = f"{MH}/public/data"
SRC = f"{MH}/src/json"

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

BASE = json.load(open(f"{DATA}/models/human_full_size.json"))
TLIST = sorted(json.load(open(f"{SRC}/targets/target-list.json"))["targets"].keys())
NV = len(BASE["vertices"]) // 3
TBIN = np.memmap(f"{DATA}/targets/targets.bin", dtype=np.int16, mode="r", shape=(len(TLIST), NV * 3))

def to_blender(v):
    # MakeHuman : Y vers le haut, en décimètres -> Blender : Z vers le haut, en mètres
    return np.stack([v[:, 0], -v[:, 2], v[:, 1]], 1) * 0.1

def morph(weights):
    v = np.array(BASE["vertices"], dtype=np.float32).reshape(-1, 3)
    for name, w in weights.items():
        key = f"data/targets/{name}.target"
        if key not in TLIST:
            print("cible absente :", name)
            continue
        v += TBIN[TLIST.index(key)].astype(np.float32).reshape(-1, 3) * 1e-3 * w
    return v

def decode_faces(d):
    """Faces au format JSON 3 de three.js."""
    f, out, i = d["faces"], [], 0
    nuv = len(d.get("uvs", [[]]))
    while i < len(f):
        t = f[i]; i += 1
        n = 4 if t & 1 else 3
        vs = f[i:i + n]; i += n
        m = 0
        if t & 2:
            m = f[i]; i += 1
        uv = None
        if t & 4:
            i += nuv
        if t & 8:
            uv = f[i:i + n]; i += n * nuv
        if t & 16:
            i += 1
        if t & 32:
            i += n
        if t & 64:
            i += 1
        if t & 128:
            i += n
        out.append((vs, uv, m))
    return out

BASE_FACES = decode_faces(BASE)
BASE_UV = BASE["uvs"][0]
BODY_MAT = [m["DbgName"] for m in BASE["materials"]].index("body")

def make_mesh(name, verts_bl, faces, uvs, parent=None):
    used = sorted({v for vs, _, _ in faces for v in vs})
    remap = {v: k for k, v in enumerate(used)}
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(verts_bl[v]) for v in used], [], [[remap[v] for v in vs] for vs, _, _ in faces])
    me.update()
    if uvs:
        layer = me.uv_layers.new(name="UV")
        k = 0
        for poly, (vs, uv, _) in zip(me.polygons, faces):
            for j, li in enumerate(poly.loop_indices):
                if uv is not None:
                    layer.data[li].uv = (uvs[uv[j] * 2], uvs[uv[j] * 2 + 1])
    for p in me.polygons:
        p.use_smooth = True
    o = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(o)
    if parent:
        o.parent = parent
    return o

TOON = os.environ.get("TOON") == "1"

def toon_mat(name, col, img_path=None, alpha=False, emit=None, estr=0.0, tex_color=True):
    """Matériau manga : ombre en deux tons nets + couleur à plat."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    dif = nt.nodes.new("ShaderNodeBsdfDiffuse")
    s2r = nt.nodes.new("ShaderNodeShaderToRGB")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.interpolation = "CONSTANT"
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (0.42, 0.40, 0.52, 1)
    ramp.color_ramp.elements[1].position = 0.18
    ramp.color_ramp.elements[1].color = (1, 1, 1, 1)
    e = ramp.color_ramp.elements.new(0.75)
    e.color = (1.18, 1.15, 1.1, 1)
    nt.links.new(dif.outputs[0], s2r.inputs[0])
    nt.links.new(s2r.outputs[0], ramp.inputs[0])
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type = "RGBA"
    mix.blend_type = "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    nt.links.new(ramp.outputs[0], mix.inputs[6])
    base = None
    if img_path and os.path.exists(img_path):
        tx = nt.nodes.new("ShaderNodeTexImage")
        tx.image = bpy.data.images.load(img_path)
        tint = nt.nodes.new("ShaderNodeMix")
        tint.data_type = "RGBA"
        tint.blend_type = "MULTIPLY"
        tint.inputs["Factor"].default_value = 1.0
        if tex_color:
            nt.links.new(tx.outputs["Color"], tint.inputs[6])
            tint.inputs[7].default_value = col
            nt.links.new(tint.outputs[2], mix.inputs[7])
        else:
            mix.inputs[7].default_value = col
        base = tx
    else:
        mix.inputs[7].default_value = col
    em = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(mix.outputs[2], em.inputs[0])
    shader = em
    if emit is not None:
        em2 = nt.nodes.new("ShaderNodeEmission")
        em2.inputs[0].default_value = emit
        em2.inputs[1].default_value = max(estr * 0.5, 1.5)
        add_s = nt.nodes.new("ShaderNodeAddShader")
        nt.links.new(em.outputs[0], add_s.inputs[0])
        nt.links.new(em2.outputs[0], add_s.inputs[1])
        shader = add_s
    if alpha and base is not None:
        tr = nt.nodes.new("ShaderNodeBsdfTransparent")
        mx = nt.nodes.new("ShaderNodeMixShader")
        nt.links.new(base.outputs["Alpha"], mx.inputs[0])
        nt.links.new(tr.outputs[0], mx.inputs[1])
        nt.links.new(shader.outputs[0], mx.inputs[2])
        shader = mx
        m.blend_method = "HASHED"
    nt.links.new(shader.outputs[0], out.inputs[0])
    return m

def outline_mat():
    m = bpy.data.materials.get("outline")
    if m:
        return m
    m = bpy.data.materials.new("outline")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs[0].default_value = (0.02, 0.015, 0.03, 1)
    nt.links.new(em.outputs[0], out.inputs[0])
    m.use_backface_culling = True
    return m

def tex_mat(name, img_path, tint=(1, 1, 1, 1), rough=0.6, sss=0.0, alpha=False, metal=0.0, sheen=0.0, emit=None, estr=0.0):
    if TOON:
        return toon_mat(name, tint, img_path, alpha, emit, estr)
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes["Principled BSDF"]
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if sheen:
        b.inputs["Sheen Weight"].default_value = sheen
    if sss:
        b.inputs["Subsurface Weight"].default_value = sss
        b.inputs["Subsurface Radius"].default_value = (0.9, 0.35, 0.2)
        b.inputs["Subsurface Scale"].default_value = 0.01
    if emit is not None:
        b.inputs["Emission Color"].default_value = emit
        b.inputs["Emission Strength"].default_value = estr
    if img_path and os.path.exists(img_path):
        tx = nt.nodes.new("ShaderNodeTexImage")
        tx.image = bpy.data.images.load(img_path)
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        nt.links.new(tx.outputs["Color"], mix.inputs[6])
        mix.inputs[7].default_value = tint
        nt.links.new(mix.outputs[2], b.inputs["Base Color"])
        if alpha:
            nt.links.new(tx.outputs["Alpha"], b.inputs["Alpha"])
            m.blend_method = "HASHED"
    else:
        b.inputs["Base Color"].default_value = tint
    return m

def flat(name, col, rough=0.5, metal=0.0, emit=None, estr=0.0, trans=0.0):
    if TOON and name != "floor":
        return toon_mat(name, col, None, False, emit, estr)
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = col
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if trans:
        b.inputs["Transmission Weight"].default_value = trans
    if emit is not None:
        b.inputs["Emission Color"].default_value = emit
        b.inputs["Emission Strength"].default_value = estr
    return m

def proxy(kind, name, body_v, parent, tint=(1, 1, 1, 1), rough=0.7, alpha=False, sheen=0.3, metal=0.0, offset=0.0):
    d_dir = f"{DATA}/proxies/{kind}/{name}"
    files = [f for f in os.listdir(d_dir) if f.endswith(".json")]
    d = json.load(open(f"{d_dir}/{files[0]}"))
    refs = np.array(d["ref_vIdxs"]).reshape(-1, 3)
    w = np.array(d["weights"], dtype=np.float32).reshape(-1, 3)
    off = np.array(d["offsets"], dtype=np.float32).reshape(-1, 3)
    pv = (body_v[refs] * w[:, :, None]).sum(1) + off
    if offset:
        # léger gonflement pour éviter que le corps ne traverse le vêtement
        c = pv.mean(0)
        pv = pv + (pv - c) * offset
    faces = decode_faces(d)
    o = make_mesh(f"{kind}_{name}", to_blender(pv), faces, d["uvs"][0] if d.get("uvs") and d["uvs"][0] else None, parent)
    mt = d["materials"][0] if d.get("materials") else {}
    img = f"{d_dir}/{mt['mapDiffuse']}" if mt.get("mapDiffuse") else None
    if TOON and kind != "eyes":
        # aplats de couleur : la texture ne sert qu'à la transparence (cheveux, cils)
        o.data.materials.append(toon_mat(f"m_{name}", tint, img if alpha else None, alpha, tex_color=False))
    else:
        o.data.materials.append(tex_mat(f"m_{name}", img, tint, rough, alpha=alpha, sheen=sheen, metal=metal))
    if kind == "clothes":
        s = o.modifiers.new("sub", "SUBSURF")
        s.levels = s.render_levels = 1
    return o

def joint(v_bl, name):
    idx = BASE["metadata"]["joint_pos_idxs"][name]
    return Vector(v_bl[idx].mean(0))

def human(cfg, x):
    root = bpy.data.objects.new(cfg["name"], None)
    bpy.context.collection.objects.link(root)
    root.location = (x, 0, 0)
    v = morph(cfg["targets"])
    # style héros : tête un peu plus grande (les yeux, sourcils et cheveux suivent)
    hc = v[BASE["metadata"]["joint_pos_idxs"]["head____head"]].mean(0)
    f = np.clip((v[:, 1] - (hc[1] - 0.25)) / 0.5, 0, 1)
    f = f * f * (3 - 2 * f)
    v = hc + (v - hc) * (1 + cfg.get("head", 0.12) * f)[:, None]
    if TOON:
        # grands yeux manga : on agrandit la zone de chaque œil (le globe suit)
        for side in ("l", "r"):
            key = f"eye.{side.upper()}____head"
            if key in BASE["metadata"]["joint_pos_idxs"]:
                ec = v[BASE["metadata"]["joint_pos_idxs"][key]].mean(0)
                d = np.linalg.norm(v - ec, axis=1)
                w = np.clip(1 - d / 0.42, 0, 1) ** 2
                v = v + (v - ec) * (0.55 * w)[:, None]
    v_bl = to_blender(v)
    body_faces = [f for f in BASE_FACES if f[2] == BODY_MAT]
    body = make_mesh(cfg["name"] + "_body", v_bl, body_faces, BASE_UV, root)
    skin = f"{DATA}/skins/{cfg['skin']}/textures"
    diff = [f for f in os.listdir(skin) if "diffuse" in f][0]
    if TOON:
        st = cfg.get("skin_tint", (1, 1, 1, 1))
        base = srgb(cfg.get("toon_skin", 0xf6d2bc))
        body.data.materials.append(toon_mat("skin_" + cfg["name"], tuple(b * t for b, t in zip(base[:3], st[:3])) + (1,)))
    else:
        body.data.materials.append(tex_mat("skin_" + cfg["name"], f"{skin}/{diff}", tint=cfg.get("skin_tint", (1, 1, 1, 1)), rough=0.5, sss=0.15))
    s = body.modifiers.new("sub", "SUBSURF")
    s.levels = s.render_levels = 1
    # le sol : on pose les pieds à z = 0
    zmin = v_bl[:, 2].min()
    root.location.z = -zmin
    proxy("eyes", "HighPolyEyes", v, root, tint=cfg.get("eye_tint", (1, 1, 1, 1)), rough=0.08, sheen=0, alpha=True)
    proxy("eyebrows", cfg.get("brows", "eyebrow001"), v, root, tint=cfg.get("hair_tint", (1, 1, 1, 1)), alpha=True, sheen=0)
    proxy("eyelashes", "Eyelashes01", v, root, alpha=True, sheen=0)
    if cfg.get("hair"):
        proxy("hair", cfg["hair"], v, root, tint=cfg.get("hair_tint", (1, 1, 1, 1)), rough=0.45, alpha=True, sheen=0.5)
    for c in cfg["clothes"]:
        proxy("clothes", c[0], v, root, tint=c[1], rough=c[2] if len(c) > 2 else 0.7, sheen=0.5, offset=0.004)
    return root, v_bl

def add(kind, loc, scale, m, parent, rot=(0, 0, 0), bevel=0.0, verts=32):
    if kind == "box":
        bpy.ops.mesh.primitive_cube_add(size=1)
    elif kind == "sphere":
        bpy.ops.mesh.primitive_uv_sphere_add(segments=verts, ring_count=verts // 2)
    elif kind == "cyl":
        bpy.ops.mesh.primitive_cylinder_add(vertices=verts)
    elif kind == "cone":
        bpy.ops.mesh.primitive_cone_add(vertices=verts)
    o = bpy.context.active_object
    o.location, o.scale, o.rotation_euler = loc, scale, rot
    if bevel:
        b = o.modifiers.new("bev", "BEVEL")
        b.width = bevel
        b.segments = 3
    for p in o.data.polygons:
        p.use_smooth = kind != "box"
    o.data.materials.append(m)
    o.parent = parent
    return o

def ring(loc, R, r, m, parent, rot=(0, 0, 0), sy=1.0):
    bpy.ops.mesh.primitive_torus_add(major_radius=R, minor_radius=r, major_segments=48, minor_segments=12)
    o = bpy.context.active_object
    o.location, o.rotation_euler, o.scale = loc, rot, (1, sy, 1)
    for p in o.data.polygons:
        p.use_smooth = True
    o.data.materials.append(m)
    o.parent = parent
    return o

def srgb(h, a=1.0):
    c = [((h >> s) & 255) / 255 for s in (16, 8, 0)]
    return (*[x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c], a)

# ------------------------------------------------------------- personnages
TOON_FACE = {"nose/nose-scale-horiz-decr": 0.8, "nose/nose-scale-vert-decr": 0.6, "nose/nose-scale-depth-decr": 0.9, "mouth/mouth-scale-horiz-decr": 0.5,
             "chin/chin-triangle": 0.7, "chin/chin-width-min": 0.5, "head/head-oval": 0.6}

def T(g, eth, m, w, h):
    face = TOON_FACE if TOON else {}
    return {**face, f"macrodetails/universal-{g}-young-{m}-{w}": 1.0, f"macrodetails/{eth}-{g}-young": 1.0,
            f"macrodetails/height/{g}-young-{m}-{w}-maxheight": h, f"macrodetails/proportions/{g}-young-{m}-{w}-idealproportions": 1.0}

CHARS = {
    "pyro": dict(name="Pyromane", targets=T("male", "caucasian", "maxmuscle", "averageweight", 0.3),
        skin="young_caucasian_male", hair="Harvey_Hawk1", hair_tint=srgb(0xff7a3d), brows="eyebrow006",
        clothes=[("Harvey_PantsBootsV1", srgb(0x3a2a24), 0.8), ("Harvey_Sweater2", srgb(0x8a2414), 0.8), ("Harvey_VestV1", srgb(0x2a2220), 0.5), ("Harvey_MadScientistGlovesV1", srgb(0x1c1414), 0.5)]),
    "givre": dict(name="Givre", targets=T("female", "caucasian", "averagemuscle", "averageweight", 0.25),
        skin="young_caucasian_female", hair="long01", hair_tint=(2.2, 2.4, 2.8, 1), brows="eyebrow010", eye_tint=(0.7, 1.0, 1.4, 1),
        clothes=[("Harvey_PantsBootsV1", srgb(0xb8c8dc), 0.7), ("Coat", srgb(0xdce8f4), 0.85)]),
    "ninja": dict(name="Ninja", targets=T("male", "asian", "averagemuscle", "minweight", 0.25),
        skin="young_asian_male", hair="short04", hair_tint=srgb(0x0c0a0c), brows="eyebrow002",
        clothes=[("Harvey_PantsBootsV1", srgb(0x2a2236), 0.75), ("Sleeveless", srgb(0x241c30), 0.8), ("Harvey_MadScientistGlovesV1", srgb(0x120e16), 0.5)]),
    "tempete": dict(name="Tempête", targets=T("male", "african", "averagemuscle", "averageweight", 0.35),
        skin="young_african_male", hair="short02", hair_tint=srgb(0x0e0c0c), brows="eyebrow004",
        clothes=[("male_worksuit01", srgb(0x27324d), 0.6), ("shoes05", srgb(0x141826), 0.5), ("Harvey_MadScientistGlovesV1", srgb(0x1a1a22), 0.5)]),
    "golem": dict(name="Golem", targets=T("male", "caucasian", "maxmuscle", "maxweight", 0.6), head=0.06,
        skin="young_caucasian_male", skin_tint=(0.62, 0.66, 0.6, 1), hair=None, brows="eyebrow007", eye_tint=(0.6, 1.4, 0.8, 1),
        clothes=[("Harvey_PantsBootsV1", srgb(0x4a4038), 0.95)]),
    "spectre": dict(name="Spectre", targets=T("male", "caucasian", "minmuscle", "minweight", 0.4),
        skin="young_caucasian_male", skin_tint=(0.78, 0.84, 0.9, 1), hair="short01", hair_tint=srgb(0xbfc6d4), brows="eyebrow001", eye_tint=(0.6, 1.4, 1.3, 1),
        clothes=[("male_casualsuit02", srgb(0x3a4050), 0.8), ("shoes02", srgb(0x1a1c24), 0.5), ("HarveyCapeV1", srgb(0xa9b3c7), 0.85)]),
    "vampire": dict(name="Vampire", targets=T("male", "caucasian", "averagemuscle", "minweight", 0.45),
        skin="young_caucasian_male", skin_tint=(0.95, 0.9, 0.92, 1), hair="short02", hair_tint=srgb(0x0a0608), brows="eyebrow006", eye_tint=(1.6, 0.4, 0.45, 1),
        clothes=[("male_elegantsuit01", srgb(0x1a0a10), 0.55), ("shoes06", srgb(0x0a0608), 0.4), ("HarveyCapeV1", srgb(0x3a0e18), 0.6)]),
}


PALETTE = {"pyro": (0x3a2a26, 0xff6a2b), "givre": (0xb8c8dc, 0x6fe7ff), "ninja": (0x2b2339, 0xb48cff), "tempete": (0x2a3550, 0xffe14a),
           "golem": (0x5a544c, 0x5dff9a), "spectre": (0x5a6478, 0x9dffe6), "vampire": (0x2a0a12, 0xff2a4a)}

def seg(a, b, r1, r2, m, parent, verts=20):
    """Cylindre effilé entre deux points (brassards, jambières)."""
    d = b - a
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=d.length)
    o = bpy.context.active_object
    o.location = (a + b) / 2
    o.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
    for p in o.data.polygons:
        p.use_smooth = True
    o.data.materials.append(m)
    o.parent = parent
    return o

def armor_kit(kind, root, v):
    """Pièces d'armure et bandes lumineuses (style jeu cartoon)."""
    J = lambda n: joint(v, n)
    a_col, g_col = PALETTE[kind]
    arm = toon_mat("k_arm_" + kind, srgb(a_col))
    glow = toon_mat("k_glow_" + kind, srgb(g_col), emit=srgb(g_col), estr=3)
    for s in ("L", "R"):
        ank, knee = J(f"foot.{s}____head"), J(f"lowerleg01.{s}____head")
        top = ank + (knee - ank) * 0.88
        seg(ank + Vector((0, -0.01, 0.02)), top, 0.068, 0.078, arm, root)
        ring(top, 0.078, 0.01, glow, root)
        add("sphere", knee + Vector((0, -0.055, 0)), (0.06, 0.035, 0.065), arm, root)
        add("box", J(f"foot.{s}____tail") + Vector((0, -0.02, 0.025)), (0.06, 0.07, 0.03), arm, root, bevel=0.012)
        wr, el = J(f"wrist.{s}____head"), J(f"lowerarm01.{s}____head")
        b_end = wr + (el - wr) * 0.62
        seg(wr, b_end, 0.042, 0.05, arm, root)
        ring(wr + (el - wr) * 0.08, 0.044, 0.007, glow, root, rot=(0, math.pi / 2, 0))
        ring(b_end, 0.05, 0.007, glow, root, rot=(0, math.pi / 2, 0))
        th0, th1 = J(f"upperleg02.{s}____head"), J(f"upperleg02.{s}____tail")
        ring(th0 + (th1 - th0) * 0.5, 0.083, 0.008, glow, root)
    hips = (J("upperleg01.L____head") + J("upperleg01.R____head")) / 2 + Vector((0, 0, 0.1))
    ring(hips, 0.165, 0.016, arm, root, sy=0.8)
    add("box", hips + Vector((0, -0.13, 0)), (0.035, 0.012, 0.025), glow, root, bevel=0.006)
    for sx in (-1, 1):
        add("box", hips + Vector((0.14 * sx, -0.05, -0.04)), (0.035, 0.03, 0.045), arm, root, bevel=0.01)
    # épaulette à deux couches sur l'épaule gauche
    sh = J("shoulder01.L____tail") if J("shoulder01.L____tail").x > 0 else J("shoulder01.R____tail")
    add("sphere", sh + Vector((0.02, 0, 0.035)), (0.085, 0.09, 0.045), arm, root, rot=(0, 0.45, 0))
    add("sphere", sh + Vector((0.05, 0, 0.0)), (0.07, 0.08, 0.035), arm, root, rot=(0, 0.9, 0))
    ring(sh + Vector((0.02, 0, 0.03)), 0.08, 0.008, glow, root, rot=(0, 0.45, 0))
    ring(J("neck01____head") + Vector((0, 0, 0.0)), 0.065, 0.01, glow, root, sy=1.1)

def accessories(kind, root, v):
    J = lambda n: joint(v, n)
    sh = {s: J(f"shoulder01.{s}____tail") for s in ("L", "R")}
    hd, top = J("head____head"), J("head____tail")
    chest = J("spine01____head")
    if kind == "pyro":
        glow = flat("p_glow", srgb(0xff6a2b), 0.4, emit=srgb(0xff7a2e), estr=6)
        armor = flat("p_armor", srgb(0x3a2a26), 0.35, 0.75)
        steel = flat("p_steel", srgb(0x9aa0ac), 0.25, 1.0)
        for s, p in sh.items():
            sx = 1 if p.x > 0 else -1
            add("sphere", p + Vector((0.025 * sx, 0, 0.04)), (0.075, 0.085, 0.035), armor, root, rot=(0, 0.45 * sx, 0))
            ring(p + Vector((0.025 * sx, 0, 0.03)), 0.07, 0.005, glow, root, rot=(0, 0.45 * sx, 0))
            ring(J(f"wrist.{s}____head") + Vector((0, 0, 0.04)), 0.042, 0.007, glow, root)
        add("box", chest + Vector((0, -0.14, 0.05)), (0.05, 0.012, 0.05), glow, root, bevel=0.004)
        back = J("spine03____head") + Vector((0, 0.17, 0.05))
        for sx in (-1, 1):
            add("cyl", back + Vector((0.07 * sx, 0, 0)), (0.05, 0.05, 0.17), steel, root)
            add("sphere", back + Vector((0.07 * sx, 0, 0.17)), (0.05, 0.05, 0.03), glow, root)
        # lunettes de soudeur relevées sur le front
        c = hd + (top - hd) * 0.72 + Vector((0, -0.07, 0))
        for sx in (-1, 1):
            add("cyl", c + Vector((0.035 * sx, -0.02, 0)), (0.025, 0.025, 0.012), glow, root, rot=(1.3, 0, 0))
        ring(hd + (top - hd) * 0.72, 0.088, 0.008, armor, root, sy=1.12)
    elif kind == "givre":
        ice = flat("g_ice", srgb(0x9fe4ff), 0.05, emit=srgb(0x3fb8ff), estr=1.5, trans=0.6)
        for p in sh.values():
            sx = 1 if p.x > 0 else -1
            for k in range(4):
                add("cone", p + Vector((0.04 * sx + 0.025 * (k - 1.5) * sx, 0.02 * (k % 2), 0.08)), (0.018, 0.018, 0.09 + 0.03 * (k % 3)), ice, root, rot=(0.25 * (k % 2) - 0.1, 0.35 * sx, 0), verts=6)
        for k in range(5):
            a = (k - 2) * 0.32
            add("cone", top + Vector((math.sin(a) * 0.07, -0.01 + math.cos(a) * 0.015, 0.01)), (0.012, 0.012, 0.05 + 0.02 * (2 - abs(k - 2))), ice, root, rot=(0, a * 0.8, 0), verts=6)
    elif kind == "ninja":
        violet = flat("n_violet", srgb(0x7a4ad0), 0.6, emit=srgb(0x6a3ac0), estr=1.2)
        cloth = flat("n_mask", srgb(0x16121c), 0.85)
        steel = flat("n_steel", srgb(0xd8dce6), 0.15, 1.0)
        ring(hd + (top - hd) * 0.62, 0.088, 0.012, violet, root, sy=1.12)
        add("cyl", hd + (top - hd) * 0.3 + Vector((0, -0.015, 0)), (0.08, 0.086, 0.05), cloth, root)
        back = J("spine03____head") + Vector((0, 0.13, 0.08))
        add("box", back, (0.022, 0.008, 0.85), steel, root, rot=(0, 0.75, 0), bevel=0.003)
        add("box", back + Vector((-0.27, 0.0, 0.29)), (0.032, 0.03, 0.22), cloth, root, rot=(0, 0.75, 0), bevel=0.005)
        ring(J("spine05____head") + Vector((0, 0, 0.02)), 0.15, 0.022, violet, root, sy=0.8)
    elif kind == "tempete":
        y = flat("t_bolt", srgb(0xffe14a), 0.3, emit=srgb(0xffd23a), estr=5)
        steel = flat("t_steel", srgb(0xb4b8c2), 0.25, 1.0)
        dark = flat("t_dark", srgb(0x141826), 0.5, 0.4)
        # visière jaune et antennes
        c = hd + (top - hd) * 0.45 + Vector((0, -0.075, 0))
        add("box", c, (0.075, 0.012, 0.016), y, root, bevel=0.005)
        for sx in (-1, 1):
            e = hd + (top - hd) * 0.5 + Vector((0.085 * sx, 0, 0))
            add("cyl", e, (0.022, 0.022, 0.03), dark, root, rot=(0, 1.57, 0))
            add("cyl", e + Vector((0.01 * sx, 0.01, 0.12)), (0.005, 0.005, 0.12), steel, root)
            add("sphere", e + Vector((0.01 * sx, 0.01, 0.25)), (0.016, 0.016, 0.016), y, root)
        for p in sh.values():
            sx = 1 if p.x > 0 else -1
            for k in range(3):
                ring(p + Vector((0.02 * sx, 0, 0.04 + k * 0.025)), 0.05 - k * 0.008, 0.008, y, root)
        add("box", chest + Vector((-0.012, -0.135, 0.07)), (0.012, 0.004, 0.045), y, root, rot=(0, -0.5, 0))
        add("box", chest + Vector((0.012, -0.135, 0.0)), (0.012, 0.004, 0.045), y, root, rot=(0, -0.5, 0))
    elif kind == "golem":
        rock = flat("go_rock", srgb(0x6d655c), 0.95)
        rock2 = flat("go_rock2", srgb(0x4a443e), 0.95)
        cry = flat("go_cry", srgb(0x5dff9a), 0.2, emit=srgb(0x4aff8a), estr=4)
        for p in sh.values():
            sx = 1 if p.x > 0 else -1
            o = add("sphere", p + Vector((0.03 * sx, 0, 0.05)), (0.13, 0.12, 0.1), rock, root, verts=8)
            add("sphere", p + Vector((0.06 * sx, 0.03, 0.15)), (0.06, 0.06, 0.06), rock2, root, verts=6)
            add("cone", p + Vector((0.04 * sx, -0.03, 0.17)), (0.02, 0.02, 0.08), cry, root, rot=(0, 0.4 * sx, 0), verts=6)
            w = J(f"wrist.{'L' if sx > 0 else 'R'}____head")
            add("sphere", w + Vector((0, 0, 0.06)), (0.07, 0.07, 0.08), rock, root, verts=8)
        add("sphere", chest + Vector((0, -0.12, 0.08)), (0.16, 0.06, 0.13), rock, root, verts=8)
        for k in range(4):
            add("box", chest + Vector((-0.08 + k * 0.05, -0.175, 0.04 + (k % 2) * 0.05)), (0.006, 0.004, 0.05), cry, root, rot=(0, 0.6 * (k % 2 * 2 - 1), 0))
    elif kind == "spectre":
        hood = flat("s_hood", srgb(0xa9b3c7), 0.8)
        cry = flat("s_glow", srgb(0x9dffe6), 0.2, emit=srgb(0x7dffe0), estr=3)
        for k in range(6):
            a = k / 6 * 6.28
            add("cone", J("spine03____head") + Vector((math.cos(a) * 0.32, math.sin(a) * 0.26, -0.2 + k * 0.1)), (0.012, 0.012, 0.03), cry, root, verts=4)
        add("cone", chest + Vector((0, -0.14, 0.06)), (0.03, 0.03, 0.04), cry, root, rot=(1.57, 0, 0), verts=4)
    elif kind == "vampire":
        red = flat("v_red", srgb(0xff2a4a), 0.4, emit=srgb(0xd0102a), estr=2.5)
        gold = flat("v_gold", srgb(0xc8a050), 0.25, 1.0)
        collar = flat("v_collar", srgb(0x3a0e18), 0.55)
        neck = J("neck01____head")
        for sx in (-1, 1):
            add("box", neck + Vector((0.07 * sx, 0.05, 0.08)), (0.06, 0.008, 0.11), collar, root, rot=(-0.25, 0.5 * sx, 0), bevel=0.004)
        add("sphere", chest + Vector((0, -0.14, 0.14)), (0.02, 0.01, 0.025), red, root)
        ring(chest + Vector((0, -0.14, 0.14)), 0.024, 0.004, gold, root, rot=(1.57, 0, 0))

# ------------------------------------------------------------- scène
if MODE.startswith("face_"):
    order = [(MODE[5:], 0.0)]
elif MODE == "lineup":
    order = [(k, (i - 3) * 0.95) for i, k in enumerate(["pyro", "givre", "ninja", "tempete", "golem", "spectre", "vampire"])]
else:
    order = [(MODE, 0.0)]
HEAD = Vector((0, 0, 1.55))
for kind, x in order:
    root, v = human(CHARS[kind], x)
    accessories(kind, root, v)
    if TOON:
        armor_kit(kind, root, v)
    HEAD = joint(v, "head____head") + root.location + Vector((0, 0, 0.09))

if TOON:
    ol = outline_mat()
    for o in list(bpy.data.objects):
        if o.type != "MESH" or "eyes" in o.name.lower() or "lash" in o.name.lower() or "brow" in o.name.lower():
            continue
        o.data.materials.append(ol)
        sm = o.modifiers.new("contour", "SOLIDIFY")
        sm.thickness = -0.009
        sm.use_flip_normals = True
        sm.offset = 1.0
        sm.material_offset = len(o.data.materials) - 1
        sm.use_rim = False
bpy.ops.mesh.primitive_plane_add(size=40)
bpy.context.active_object.data.materials.append(flat("floor", srgb(0x1a1214), 0.45, 0.1))
world = bpy.data.worlds.new("w")
scene.world = world
world.use_nodes = True
world.node_tree.nodes["Background"].inputs["Color"].default_value = srgb(0x3a3a40) if TOON else srgb(0x140c18)
world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.8

def light(loc, energy, col, size, tgt=(0, 0, 1.1)):
    ld = bpy.data.lights.new("l" + str(len(bpy.data.lights)), "AREA")
    ld.energy, ld.color, ld.size = energy, srgb(col)[:3], size
    o = bpy.data.objects.new(ld.name, ld)
    bpy.context.collection.objects.link(o)
    o.location = loc
    o.rotation_euler = (Vector(tgt) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()

light((2.2, -3.0, 3.2), 700, 0xffe2c8, 2.5)
light((-2.6, 2.4, 2.6), 650, 0x6fdcff, 2.0)
light((2.8, 2.2, 2.0), 450, 0xff7a3d, 2.0)
light((-2.8, -3.2, 1.4), 220, 0xd8ccff, 3.0)

cam_d = bpy.data.cameras.new("cam")
if MODE == "lineup":
    cam_loc, tgt, cam_d.lens = (0.0, -9.5, 1.35), (0, 0, 1.0), 42
elif MODE.startswith("face_"):
    tgt = tuple(HEAD)
    cam_loc, cam_d.lens = (HEAD.x + 0.22, HEAD.y - 0.85, HEAD.z + 0.05), 75
else:
    cam_loc, tgt, cam_d.lens = (0.5, -2.05, 1.35), (0, 0, 1.0), 50
cam = bpy.data.objects.new("cam", cam_d)
bpy.context.collection.objects.link(cam)
cam.location = cam_loc
cam.rotation_euler = (Vector(tgt) - Vector(cam_loc)).to_track_quat("-Z", "Y").to_euler()
scene.camera = cam
scene.render.engine = "BLENDER_EEVEE" if TOON else "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = SAMPLES
scene.cycles.use_denoising = False
scene.render.resolution_x = 1800 if MODE == "lineup" else 800
scene.render.resolution_y = 760 if MODE == "lineup" else (800 if MODE.startswith("face_") else 1000)
if TOON:
    scene.view_settings.view_transform = "Standard"
    scene.eevee.taa_render_samples = 16
else:
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Punchy"
scene.render.filepath = OUT
bpy.ops.render.render(write_still=True)
print("RENDU OK", OUT)
