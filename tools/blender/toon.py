# Personnages de Brasier créés de zéro, style cartoon / manga (aplats de couleur,
# contour noir, grands yeux). Le corps est sculpté à partir d'un squelette
# (modificateur Peau + subdivision), la tête, les yeux, les cheveux, la tenue et
# les armures sont construits pièce par pièce.
#   xvfb-run blender -b -P toon.py -- <sortie.png> <perso|lineup>
import bpy, math, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
OUT, MODE = argv[0], argv[1]

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

def srgb(h, a=1.0):
    c = [((h >> s) & 255) / 255 for s in (16, 8, 0)]
    return (*[x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c], a)

# ------------------------------------------------------------- matériaux
MATS = {}
def toon(hexcol, emit=0.0, name=None):
    key = (hexcol, emit)
    if key in MATS:
        return MATS[key]
    m = bpy.data.materials.new(name or f"t{hexcol:06x}")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    dif = nt.nodes.new("ShaderNodeBsdfDiffuse")
    s2r = nt.nodes.new("ShaderNodeShaderToRGB")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    cr = ramp.color_ramp
    cr.interpolation = "CONSTANT"
    cr.elements[0].position, cr.elements[0].color = 0.0, (0.5, 0.47, 0.6, 1)
    cr.elements[1].position, cr.elements[1].color = 0.2, (1, 1, 1, 1)
    e = cr.elements.new(0.8)
    e.color = (1.12, 1.1, 1.06, 1)
    nt.links.new(dif.outputs[0], s2r.inputs[0])
    nt.links.new(s2r.outputs[0], ramp.inputs[0])
    mix = nt.nodes.new("ShaderNodeMix")
    mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
    mix.inputs["Factor"].default_value = 1.0
    nt.links.new(ramp.outputs[0], mix.inputs[6])
    mix.inputs[7].default_value = srgb(hexcol)
    em = nt.nodes.new("ShaderNodeEmission")
    nt.links.new(mix.outputs[2], em.inputs[0])
    sh = em
    if emit:
        e2 = nt.nodes.new("ShaderNodeEmission")
        e2.inputs[0].default_value = srgb(hexcol)
        e2.inputs[1].default_value = emit
        ad = nt.nodes.new("ShaderNodeAddShader")
        nt.links.new(em.outputs[0], ad.inputs[0])
        nt.links.new(e2.outputs[0], ad.inputs[1])
        sh = ad
    nt.links.new(sh.outputs[0], out.inputs[0])
    MATS[key] = m
    return m

def unlit(hexcol):
    key = ("u", hexcol)
    if key in MATS:
        return MATS[key]
    m = bpy.data.materials.new(f"u{hexcol:06x}")
    m.use_nodes = True
    nt = m.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs[0].default_value = srgb(hexcol)
    nt.links.new(em.outputs[0], out.inputs[0])
    MATS[key] = m
    return m

OUTLINE = bpy.data.materials.new("contour")
OUTLINE.use_nodes = True
for n in list(OUTLINE.node_tree.nodes):
    OUTLINE.node_tree.nodes.remove(n)
_o = OUTLINE.node_tree.nodes.new("ShaderNodeOutputMaterial")
_e = OUTLINE.node_tree.nodes.new("ShaderNodeEmission")
_e.inputs[0].default_value = (0.015, 0.012, 0.02, 1)
OUTLINE.node_tree.links.new(_e.outputs[0], _o.inputs[0])
OUTLINE.use_backface_culling = True

# ------------------------------------------------------------- outils
def finish(o, m, parent, smooth=True, outline=0.008):
    o.data.materials.append(m)
    for p in o.data.polygons:
        p.use_smooth = smooth
    o.parent = parent
    if outline:
        o.data.materials.append(OUTLINE)
        sm = o.modifiers.new("contour", "SOLIDIFY")
        sm.thickness, sm.offset, sm.use_flip_normals, sm.use_rim = -outline, 1.0, True, False
        sm.material_offset = 1
    return o

def sphere(loc, scale, m, parent, rot=(0, 0, 0), seg=32, outline=0.008):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=seg // 2)
    o = bpy.context.active_object
    o.location, o.scale, o.rotation_euler = loc, scale, rot
    return finish(o, m, parent, outline=outline)

def box(loc, scale, m, parent, rot=(0, 0, 0), bevel=0.01, outline=0.006):
    bpy.ops.mesh.primitive_cube_add(size=1)
    o = bpy.context.active_object
    o.location, o.scale, o.rotation_euler = loc, scale, rot
    if bevel:
        b = o.modifiers.new("bev", "BEVEL")
        b.width, b.segments = bevel, 3
    return finish(o, m, parent, smooth=True, outline=outline)

def seg(a, b, r1, r2, m, parent, verts=24, outline=0.007):
    d = b - a
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=d.length)
    o = bpy.context.active_object
    o.location = (a + b) / 2
    o.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
    return finish(o, m, parent, outline=outline)

def ring(loc, R, r, m, parent, rot=(0, 0, 0), sy=1.0, outline=0.0):
    bpy.ops.mesh.primitive_torus_add(major_radius=R, minor_radius=r, major_segments=40, minor_segments=8)
    o = bpy.context.active_object
    o.location, o.rotation_euler, o.scale = loc, rot, (1, sy, 1)
    return finish(o, m, parent, outline=outline)

def cone(loc, r, h, m, parent, rot=(0, 0, 0), verts=12, outline=0.006):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r, radius2=0, depth=h)
    o = bpy.context.active_object
    o.location, o.rotation_euler = loc, rot
    return finish(o, m, parent, outline=outline)

# ------------------------------------------------------------- corps sculpté
def body_mesh(name, P, parent, mat):
    """Squelette -> corps lisse : chaque os est une arête, chaque articulation a un rayon."""
    verts, edges, radii = [], [], []
    idx = {}
    def v(key, co, r):
        idx[key] = len(verts)
        verts.append(co)
        radii.append(r)
    for key, (co, r) in P.items():
        v(key, co, r)
    for a, b in BONES:
        edges.append((idx[a], idx[b]))
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(c) for c in verts], edges, [])
    o = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(o)
    sk = o.modifiers.new("peau", "SKIN")
    sk.use_smooth_shade = True
    for i, sv in enumerate(me.skin_vertices[0].data):
        sv.radius = (radii[i], radii[i] * 0.9)
    me.skin_vertices[0].data[idx["pelvis"]].use_root = True
    sub = o.modifiers.new("lisse", "SUBSURF")
    sub.levels = sub.render_levels = 2
    o.data.materials.append(mat)
    o.parent = parent
    o.data.materials.append(OUTLINE)
    sm = o.modifiers.new("contour", "SOLIDIFY")
    sm.thickness, sm.offset, sm.use_flip_normals, sm.use_rim, sm.material_offset = -0.009, 1.0, True, False, 1
    return o

BONES = [("pelvis", "waist"), ("waist", "chest"), ("chest", "neck"), ("neck", "neck2"),
         ("chest", "shL"), ("shL", "elL"), ("elL", "wrL"), ("wrL", "haL"),
         ("chest", "shR"), ("shR", "elR"), ("elR", "wrR"), ("wrR", "haR"),
         ("pelvis", "hipL"), ("hipL", "knL"), ("knL", "anL"), ("anL", "toL"),
         ("pelvis", "hipR"), ("hipR", "knR"), ("knR", "anR"), ("anR", "toR")]

def skeleton(c):
    """Positions et rayons des articulations (T-pose), selon la carrure."""
    f, m = c["fem"], c["build"]  # fem 0..1, build 0.8 (fin) .. 1.4 (massif)
    sw = 0.2 * m * (1 - 0.12 * f)          # demi-largeur d'épaules
    hw = 0.1 * (1 + 0.25 * f) * min(m, 1.15)
    P = {
        "pelvis": (Vector((0, 0, 0.98)), 0.13 * (1 + 0.25 * f) * min(m, 1.2)),
        "waist": (Vector((0, 0, 1.13)), 0.105 * m * (1 - 0.15 * f)),
        "chest": (Vector((0, 0, 1.36)), 0.14 * m * (1 - 0.05 * f)),
        "neck": (Vector((0, 0, 1.53)), 0.05 * min(m, 1.2)),
        "neck2": (Vector((0, 0, 1.6)), 0.045 * min(m, 1.2)),
    }
    for s, sx in (("L", 1), ("R", -1)):
        P["sh" + s] = (Vector((sw * sx, 0, 1.47)), 0.08 * m)
        P["el" + s] = (Vector(((sw + 0.27) * sx, 0, 1.47)), 0.055 * m)
        P["wr" + s] = (Vector(((sw + 0.51) * sx, 0, 1.47)), 0.043 * m)
        P["ha" + s] = (Vector(((sw + 0.6) * sx, 0, 1.47)), 0.045 * m)
        P["hip" + s] = (Vector((hw * sx, 0, 0.9)), 0.095 * m * (1 + 0.15 * f))
        P["kn" + s] = (Vector((hw * 0.9 * sx, -0.01, 0.5)), 0.062 * m)
        P["an" + s] = (Vector((hw * 0.85 * sx, 0, 0.09)), 0.04 * m)
        P["to" + s] = (Vector((hw * 0.85 * sx, -0.13, 0.04)), 0.035 * m)
    return P

# ------------------------------------------------------------- tête manga
def head(c, P, parent):
    hc = P["neck2"][0] + Vector((0, -0.005, 0.15))
    R = 0.158 * c.get("head", 1.0)
    skin = toon(c["skin"])
    bpy.ops.mesh.primitive_uv_sphere_add(segments=40, ring_count=24)
    o = bpy.context.active_object
    for vx in o.data.vertices:
        x, y, z = vx.co
        # menton fin et joues : le bas du visage se resserre et s'allonge
        if z < 0:
            t = -z
            x *= 1 - 0.38 * t ** 1.5
            y *= 1 - 0.22 * t
            z *= 1.18
            if y < 0:
                y *= 1 - 0.1 * t
        y *= 1.02 if y > 0 else 0.92
        vx.co = (x, y, z)
    o.location, o.scale = hc, (R * 0.92, R, R * 1.02)
    finish(o, skin, parent, outline=0.007)
    # oreilles
    for sx in (-1, 1):
        sphere(hc + Vector((R * 0.9 * sx, 0.01, -0.01)), (0.018, 0.03, 0.04), skin, parent, outline=0.004)
    # yeux : blanc, iris, pupille, reflet, cils
    eye_y = hc.y - R * 0.88
    for sx in (-1, 1):
        ex, ez = 0.052 * sx, hc.z - 0.005
        rot = (math.radians(90), 0, math.radians(-22 * sx))
        def disc(dx, dz, w, h, col, dy=0.0, ol=0.0):
            bpy.ops.mesh.primitive_circle_add(vertices=32, radius=1, fill_type="NGON")
            d = bpy.context.active_object
            d.location = (hc.x + ex + dx, eye_y + dy - abs(ex) * 0.38, ez + dz)
            d.rotation_euler, d.scale = rot, (w, h, 1)
            finish(d, unlit(col), parent, outline=0)
            return d
        disc(0, 0, 0.034, 0.04, 0xffffff, 0.0)
        disc(0.003 * sx, -0.003, 0.024, 0.033, c["eyes"], -0.002)
        disc(0.003 * sx, -0.004, 0.012, 0.018, 0x101018, -0.003)
        disc(-0.008 * sx, 0.01, 0.007, 0.008, 0xffffff, -0.004)
        # cils (trait épais au-dessus) et sourcil
        bpy.ops.mesh.primitive_torus_add(major_radius=0.038, minor_radius=0.0055, major_segments=24, minor_segments=6)
        l = bpy.context.active_object
        l.location = (hc.x + ex, eye_y - abs(ex) * 0.38 - 0.005, ez + 0.004)
        l.rotation_euler, l.scale = rot, (1.0, 1.05, 1)
        finish(l, unlit(0x141018), parent, outline=0)
        for vv in l.data.vertices:
            if vv.co.y < 0:
                vv.co.y = 0  # ne garde que l'arc du haut
        box((hc.x + ex * 1.05, eye_y - abs(ex) * 0.42 - 0.004, ez + 0.06), (0.05, 0.004, 0.009), unlit(c["hair"]), parent, rot=(0, 0, math.radians(-14 * sx) * (1 if c.get("angry") else -0.4)), bevel=0.003, outline=0)
    # nez et bouche
    cone((hc.x, eye_y - 0.012, hc.z - 0.055), 0.008, 0.02, skin, parent, rot=(math.radians(-80), 0, 0), outline=0.002)
    box((hc.x, eye_y + 0.012, hc.z - 0.1), (0.028 if not c.get("fem") else 0.022, 0.004, 0.004), unlit(0x7a2a30), parent, bevel=0.0015, outline=0)
    return hc, R

def hair(c, hc, R, parent):
    m = toon(c["hair"])
    style = c["hair_style"]
    if style == "bald":
        return
    # calotte
    bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16)
    o = bpy.context.active_object
    for vx in o.data.vertices:
        if vx.co.z < -0.15 and vx.co.y < 0.2:
            vx.co.z = -0.15 + (vx.co.z + 0.15) * 0.2
    o.location, o.scale = hc + Vector((0, 0.012, 0.03)), (R * 1.0, R * 1.04, R * 1.0)
    finish(o, m, parent, outline=0.007)
    # mèches
    def lock(base, d, r, L, tilt):
        tip = base + d.normalized() * L
        seg(base, tip, r, 0.002, m, parent, verts=10, outline=0.004)
    if style == "spiky":
        for i in range(9):
            a = math.radians(-70 + i * 17.5)
            b = hc + Vector((math.sin(a) * R * 0.7, math.cos(a) * R * 0.5, R * 0.85))
            lock(b, Vector((math.sin(a) * 0.6, 0.35 + math.cos(a) * 0.2, 1.0)), 0.035, 0.13, 0)
        for i in range(4):
            x = (i - 1.5) * 0.04
            lock(hc + Vector((x, -R * 0.75, R * 0.72)), Vector((x * 2, -0.5, -0.9)), 0.026, 0.09, 0)
    elif style == "long":
        for i in range(12):
            a = math.radians(-100 + i * 18.2)
            b = hc + Vector((math.sin(a) * R * 0.92, math.cos(a) * R * 0.9, R * 0.35))
            lock(b, Vector((math.sin(a) * 0.15, math.cos(a) * 0.12 + 0.05, -1.0)), 0.04, 0.42, 0)
        for i in range(5):
            x = (i - 2) * 0.035
            lock(hc + Vector((x, -R * 0.82, R * 0.72)), Vector((x * 1.5, -0.35, -1.0)), 0.026, 0.1, 0)
    elif style == "short":
        for i in range(10):
            a = math.radians(-80 + i * 18)
            b = hc + Vector((math.sin(a) * R * 0.6, math.cos(a) * R * 0.3 + R * 0.2, R * 0.85))
            lock(b, Vector((math.sin(a) * 0.25, 1.0, 0.15)), 0.042, 0.1, 0)
        for i in range(5):
            x = (i - 2) * 0.035
            lock(hc + Vector((x, -R * 0.8, R * 0.7)), Vector((x * 2.5, -0.4, -0.8)), 0.024, 0.07, 0)
    elif style == "mohawk":
        for i in range(7):
            b = hc + Vector((0, -R * 0.6 + i * R * 0.25, R * 0.9 - abs(i - 2) * 0.01))
            lock(b, Vector((0, 0.2 + i * 0.12, 1.0)), 0.03, 0.15 - abs(i - 3) * 0.015, 0)

# ------------------------------------------------------------- tenue et armures
def outfit(c, P, parent):
    a = toon(c["armor"])
    g = toon(c["glow"], emit=3.0)
    d = toon(c["dark"])
    J = lambda k: P[k][0]
    for s, sx in (("L", 1), ("R", -1)):
        # bottes armurées
        an, kn = J("an" + s), J("kn" + s)
        top = an + (kn - an) * 0.85
        seg(an + Vector((0, 0, -0.03)), top, 0.068, 0.078, a, parent)
        ring(top, 0.078, 0.011, g, parent)
        sphere(kn + Vector((0, -0.05, 0)), (0.055, 0.025, 0.06), a, parent)
        box(J("to" + s) + Vector((0, 0.03, 0.0)), (0.1, 0.2, 0.07), a, parent, bevel=0.025)
        box(J("to" + s) + Vector((0, 0.04, -0.035)), (0.11, 0.22, 0.025), d, parent, bevel=0.008)
        # brassards et gants
        wr, el = J("wr" + s), J("el" + s)
        e = wr + (el - wr) * 0.6
        seg(wr, e, 0.045, 0.053, a, parent)
        ring(e, 0.053, 0.008, g, parent, rot=(0, math.pi / 2, 0))
        ring(wr + (el - wr) * 0.06, 0.046, 0.008, g, parent, rot=(0, math.pi / 2, 0))
        box(J("ha" + s) + Vector((0.025 * sx, 0, 0)), (0.11, 0.05, 0.085), d, parent, bevel=0.02)
        box(J("ha" + s) + Vector((-0.005 * sx, -0.035, 0.0)), (0.035, 0.03, 0.03), d, parent, rot=(0, 0, 0.5 * sx), bevel=0.01)
        # sangle de cuisse
        h, k = J("hip" + s), J("kn" + s)
        ring(h + (k - h) * 0.45, 0.075 * c["build"], 0.009, g, parent)
    # ceinture et sacoches
    pv = J("pelvis") + Vector((0, 0, 0.06))
    ring(pv, 0.15 * c["build"] * (1 + 0.15 * c["fem"]), 0.018, d, parent, sy=0.78)
    box(pv + Vector((0, -0.12 * c["build"], 0)), (0.06, 0.02, 0.04), g, parent, bevel=0.008)
    for sx in (-1, 1):
        box(pv + Vector((0.13 * sx * c["build"], -0.04, -0.05)), (0.05, 0.045, 0.06), d, parent, bevel=0.012)
    # plastron et col
    ch = J("chest")
    sphere(ch + Vector((0, -0.075, 0.03)), (0.15 * c["build"], 0.07, 0.115), a, parent)
    box(ch + Vector((0, -0.15, 0.04)), (0.05, 0.01, 0.05), g, parent, rot=(0, 0, math.pi / 4), bevel=0.006)
    ring(J("neck"), 0.055 * min(c["build"], 1.2), 0.012, g, parent)
    # épaulettes
    for s, sx in (("L", 1), ("R", -1)):
        sh = J("sh" + s)
        sphere(sh + Vector((0.02 * sx, 0, 0.045)), (0.11 * c["build"], 0.1, 0.045), a, parent, rot=(0, 0.35 * sx, 0))
        ring(sh + Vector((0.01 * sx, 0, 0.035)), 0.088 * c["build"], 0.009, g, parent, rot=(0, 0.35 * sx, 0))


def signature(key, c, P, hc, R, parent):
    """Accessoires propres à chaque personnage (on les reconnaît au premier coup d'œil)."""
    J = lambda k: P[k][0]
    g = toon(c["glow"], emit=3.0)
    a = toon(c["armor"])
    d = toon(c["dark"])
    ch, b = J("chest"), c["build"]
    back = ch + Vector((0, 0.15 * b, 0))
    if key == "pyro":
        for sx in (-1, 1):
            seg(back + Vector((0.07 * sx, 0.02, -0.14)), back + Vector((0.07 * sx, 0.02, 0.14)), 0.055, 0.055, toon(0x9aa0ac), parent)
            sphere(back + Vector((0.07 * sx, 0.02, 0.15)), (0.056, 0.056, 0.03), g, parent, outline=0.004)
        ring(hc + Vector((0, 0, R * 0.55)), R * 0.98, 0.012, d, parent, sy=1.05)
        for sx in (-1, 1):
            sphere(hc + Vector((0.05 * sx, -R * 0.85, R * 0.6)), (0.03, 0.015, 0.03), g, parent, outline=0.004)
    elif key == "givre":
        ice = toon(0xbff2ff, emit=1.5)
        for i in range(5):
            cone(hc + Vector(((i - 2) * 0.045, -0.02, R * 1.05 - abs(i - 2) * 0.01)), 0.014, 0.07 + 0.03 * (2 - abs(i - 2)), ice, parent, rot=(0, (i - 2) * 0.3, 0), verts=5)
        bpy.ops.mesh.primitive_cone_add(vertices=32, radius1=0.33, radius2=0.18, depth=0.62, end_fill_type="NOTHING")
        o = bpy.context.active_object
        o.location, o.scale = J("pelvis") + Vector((0, 0.02, -0.12)), (1, 0.75, 1)
        for vx in o.data.vertices:
            if vx.co.y < -0.08:
                vx.co.y = -0.08  # manteau ouvert devant
        finish(o, a, parent)
        for sx in (-1, 1):
            for k in range(3):
                cone(J("sh" + ("L" if sx > 0 else "R")) + Vector((0.03 * sx + (k - 1) * 0.03 * sx, (k - 1) * 0.02, 0.1)), 0.016, 0.1 + 0.03 * (k % 2), ice, parent, rot=(0, 0.4 * sx, 0), verts=5)
    elif key == "ninja":
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16)
        o = bpy.context.active_object
        for vx in o.data.vertices:
            if vx.co.z > -0.32:
                vx.co.z = -0.32
        o.location, o.scale = hc + Vector((0, -0.008, -0.01)), (R * 0.97, R * 1.03, R * 1.06)
        finish(o, d, parent, outline=0.006)
        ring(hc + Vector((0, 0, R * 0.45)), R * 0.98, 0.016, g, parent)
        for k in range(2):
            seg(hc + Vector((0.02 * (k * 2 - 1), R * 0.95, R * 0.45)), hc + Vector((0.06 * (k * 2 - 1), R * 0.95 + 0.25, R * 0.2)), 0.018, 0.008, g, parent, verts=8)
        kat_a, kat_b = back + Vector((-0.25, 0.04, -0.3)), back + Vector((0.3, 0.04, 0.38))
        seg(kat_a, kat_b, 0.014, 0.01, toon(0xd8dce6), parent, verts=8)
        seg(kat_b, kat_b + (kat_b - kat_a).normalized() * 0.22, 0.022, 0.022, d, parent, verts=8)
    elif key == "tempete":
        for sx in (-1, 1):
            base = hc + Vector((R * 0.85 * sx, 0, R * 0.1))
            sphere(base, (0.03, 0.03, 0.03), d, parent, outline=0.004)
            seg(base, base + Vector((0.02 * sx, 0.02, 0.3)), 0.008, 0.005, toon(0xb4b8c2), parent, verts=8, outline=0.003)
            sphere(base + Vector((0.02 * sx, 0.02, 0.31)), (0.022, 0.022, 0.022), g, parent, outline=0.003)
            sh = J("sh" + ("L" if sx > 0 else "R"))
            for k in range(3):
                ring(sh + Vector((0.01 * sx, 0, 0.09 + k * 0.03)), 0.06 - k * 0.01, 0.01, g, parent)
        box(ch + Vector((-0.015, -0.16, 0.06)), (0.025, 0.01, 0.09), g, parent, rot=(0, -0.5, 0), bevel=0.004, outline=0.003)
        box(ch + Vector((0.015, -0.16, -0.02)), (0.025, 0.01, 0.09), g, parent, rot=(0, -0.5, 0), bevel=0.004, outline=0.003)
    elif key == "golem":
        rock = toon(0x6d655c)
        for sx in (-1, 1):
            sh = J("sh" + ("L" if sx > 0 else "R"))
            bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=1)
            o = bpy.context.active_object
            o.location, o.scale, o.rotation_euler = sh + Vector((0.04 * sx, 0, 0.09)), (0.16, 0.15, 0.12), (0.3, 0.4 * sx, 0.2)
            finish(o, rock, parent, smooth=False)
            cone(sh + Vector((0.05 * sx, -0.04, 0.22)), 0.03, 0.12, g, parent, rot=(0, 0.4 * sx, 0), verts=5)
            bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=1)
            o = bpy.context.active_object
            o.location, o.scale = J("ha" + ("L" if sx > 0 else "R")) + Vector((0.03 * sx, 0, 0)), (0.09, 0.08, 0.09)
            finish(o, rock, parent, smooth=False)
        for k in range(4):
            box(ch + Vector((-0.08 + k * 0.055, -0.19, 0.0 + (k % 2) * 0.06)), (0.012, 0.008, 0.09), g, parent, rot=(0, 0.6 * (k % 2 * 2 - 1), 0), bevel=0.003, outline=0)
        box(hc + Vector((0, -R * 0.82, R * 0.28)), (R * 1.3, 0.04, 0.035), rock, parent, bevel=0.01)
    elif key == "spectre":
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16)
        o = bpy.context.active_object
        bm = [vx for vx in o.data.vertices]
        o.location, o.scale = hc + Vector((0, 0.03, 0.03)), (R * 1.22, R * 1.3, R * 1.28)
        finish(o, a, parent)
        o.modifiers.new("sol", "SOLIDIFY").thickness = 0.04
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="DESELECT"); bpy.ops.object.mode_set(mode="OBJECT")
        for vx in o.data.vertices:
            vx.select = vx.co.y < -0.3 and vx.co.z > -0.85
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.delete(type="VERT"); bpy.ops.object.mode_set(mode="OBJECT")
        for i in range(9):
            ang = math.pi * (0.1 + i * 0.1)
            L = 0.95 - (i % 2) * 0.22
            top = ch + Vector((math.cos(ang) * 0.2 * b, 0.12 + math.sin(ang) * 0.06, 0.12))
            seg(top, top + Vector((math.cos(ang) * 0.1, 0.08, -L)), 0.05, 0.015, a if i % 2 else d, parent, verts=6, outline=0.004)
        for i in range(6):
            t = i / 6 * 6.28
            cone(ch + Vector((math.cos(t) * 0.42, math.sin(t) * 0.35, -0.3 + i * 0.12)), 0.018, 0.05, g, parent, verts=4, outline=0)
    elif key == "vampire":
        for sx in (-1, 1):
            box(J("neck") + Vector((0.08 * sx, 0.05, 0.1)), (0.08, 0.012, 0.16), d, parent, rot=(-0.3, 0.55 * sx, 0), bevel=0.006)
        bpy.ops.mesh.primitive_cone_add(vertices=32, radius1=0.38, radius2=0.2, depth=1.05, end_fill_type="NOTHING")
        o = bpy.context.active_object
        o.location, o.scale = ch + Vector((0, 0.04, -0.4)), (1, 0.7, 1)
        for vx in o.data.vertices:
            if vx.co.y < 0.02:
                vx.co.y = 0.02 + (vx.co.y - 0.02) * 0.05  # cape seulement dans le dos
        finish(o, toon(0x1a0a10), parent)
        inner = o.copy(); inner.data = o.data.copy(); bpy.context.collection.objects.link(inner)
        inner.scale = (0.97, 0.68, 0.99)
        inner.data.materials.clear(); inner.data.materials.append(toon(0xa01830))
        inner.modifiers.clear()
        sphere(ch + Vector((0, -0.16, 0.14)), (0.025, 0.012, 0.03), g, parent, outline=0.003)
        for sx in (-1, 1):
            cone(hc + Vector((0.016 * sx, -R * 0.87, -R * 0.62)), 0.006, 0.02, toon(0xffffff), parent, rot=(math.pi + 0.3, 0, 0), verts=6, outline=0)

# ------------------------------------------------------------- les personnages
CHARS = {
    "pyro": dict(name="Pyromane", fem=0, build=1.12, skin=0xf2c4a4, eyes=0xff7a2e, hair=0xff6a2b, hair_style="mohawk", angry=True,
                 suit=0x3a2421, armor=0x5a3a32, dark=0x1c1416, glow=0xff6a2b),
    "givre": dict(name="Givre", fem=1, build=0.95, skin=0xf6d6c8, eyes=0x6fe7ff, hair=0xeaf4ff, hair_style="long",
                  suit=0x56718f, armor=0xdce8f4, dark=0x2a3a52, glow=0x6fe7ff),
    "ninja": dict(name="Ninja", fem=0, build=0.92, skin=0xf0cfae, eyes=0xb48cff, hair=0x141018, hair_style="short", angry=True,
                  suit=0x2b2339, armor=0x3a3050, dark=0x141019, glow=0xb48cff),
    "tempete": dict(name="Tempête", fem=0, build=1.02, skin=0xb07850, eyes=0xffe14a, hair=0xfff2a0, hair_style="spiky",
                    suit=0x27324d, armor=0x3a4a70, dark=0x141826, glow=0xffe14a),
    "golem": dict(name="Golem", fem=0, build=1.42, skin=0x8a8478, eyes=0x5dff9a, hair=0x4a443e, hair_style="bald", angry=True, head=0.92,
                  suit=0x4a4038, armor=0x6d655c, dark=0x2a2622, glow=0x5dff9a),
    "spectre": dict(name="Spectre", fem=0, build=0.88, skin=0xdfe6ee, eyes=0x9dffe6, hair=0xc8d0de, hair_style="long",
                    suit=0x343a4d, armor=0xa9b3c7, dark=0x1c2030, glow=0x9dffe6),
    "vampire": dict(name="Vampire", fem=0, build=0.98, skin=0xf2e6e6, eyes=0xff2a4a, hair=0x120a0e, hair_style="short", angry=True,
                    suit=0x2a0f16, armor=0x3a0e18, dark=0x0f0a0e, glow=0xff2a4a),
}

def character(key, x):
    c = CHARS[key]
    root = bpy.data.objects.new(c["name"], None)
    bpy.context.collection.objects.link(root)
    root.location = (x, 0, 0)
    P = skeleton(c)
    body_mesh(c["name"] + "_corps", P, root, toon(c["suit"]))
    # mains et cou couleur peau
    sphere(P["neck2"][0], (0.05, 0.05, 0.06), toon(c["skin"]), root, outline=0.004)
    hc, R = head(c, P, root)
    hair(c, hc, R, root)
    outfit(c, P, root)
    signature(key, c, P, hc, R, root)
    return root

order = [(k, (i - 3) * 1.75) for i, k in enumerate(CHARS)] if MODE == "lineup" else [(MODE, 0.0)]
for k, x in order:
    character(k, x)

# ------------------------------------------------------------- scène
world = bpy.data.worlds.new("w")
scene.world = world
world.use_nodes = True
world.node_tree.nodes["Background"].inputs["Color"].default_value = srgb(0x3c3c42)
sun = bpy.data.lights.new("soleil", "SUN")
sun.energy = 3.5
so = bpy.data.objects.new("soleil", sun)
bpy.context.collection.objects.link(so)
so.rotation_euler = (math.radians(50), math.radians(-20), math.radians(-30))
cam_d = bpy.data.cameras.new("cam")
if MODE == "lineup":
    cam_loc, tgt, cam_d.lens = (0, -15.5, 1.2), (0, 0, 1.0), 45
else:
    cam_loc, tgt, cam_d.lens = (0.25, -3.6, 1.25), (0, 0, 1.0), 45
cam = bpy.data.objects.new("cam", cam_d)
bpy.context.collection.objects.link(cam)
cam.location = cam_loc
cam.rotation_euler = (Vector(tgt) - Vector(cam_loc)).to_track_quat("-Z", "Y").to_euler()
scene.camera = cam
scene.render.engine = "BLENDER_EEVEE"
scene.eevee.taa_render_samples = 16
scene.view_settings.view_transform = "Standard"
scene.render.resolution_x = 2400 if MODE == "lineup" else 700
scene.render.resolution_y = 760 if MODE == "lineup" else 900
scene.render.filepath = OUT
bpy.ops.render.render(write_still=True)
print("RENDU OK", OUT)
