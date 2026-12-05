# Kit de départ pour créer un personnage de Brasier dans Blender.
#   blender -b -P kit.py -- <sortie.blend>
# Contient : les articulations du jeu (vides nommés), un personnage actuel en
# fil de fer comme modèle de taille, et un texte « LISEZ-MOI ».
import bpy, sys
argv = sys.argv[sys.argv.index("--") + 1:]
OUT = argv[0]
GLB = "/home/user/brasier/assets/web/char_pyro.glb"
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene

def new_col(name):
    c = bpy.data.collections.new(name)
    sc.collection.children.link(c)
    return c

# 1. articulations : on importe et on ne garde que les vides
bpy.ops.import_scene.gltf(filepath=GLB)
keep = {"root", "body", "head", "armL", "foreL", "armR", "legL", "legR", "shinL", "shinR", "tip", "gun_pistol"}
for o in list(bpy.data.objects):
    if o.type != "EMPTY" or o.name not in keep:
        bpy.data.objects.remove(o, do_unlink=True)
joints = new_col("1 · Articulations (ne pas renommer)")
for o in list(bpy.data.objects):
    for c in list(o.users_collection):
        c.objects.unlink(o)
    joints.objects.link(o)
    o.empty_display_type = "SPHERE" if o.name not in ("root", "body") else "PLAIN_AXES"
    o.empty_display_size = 0.04 if o.name not in ("root", "body") else 0.25
    o.show_name = True
    o.show_in_front = True
bpy.data.objects["gun_pistol"].name = "main_droite_arme"
bpy.data.objects["main_droite_arme"].empty_display_type = "ARROWS"

# 2. référence : le personnage actuel en fil de fer, non sélectionnable
before = set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=GLB)
ref = new_col("2 · Référence de taille (Pyromane actuel)")
def in_gun(o):
    p = o
    while p:
        if p.name.split(".")[0].startswith("gun_"):
            return True
        p = p.parent
    return False
guns = {o for o in set(bpy.data.objects) - before if in_gun(o)}
for o in set(bpy.data.objects) - before:
    if o in guns:
        continue
    mw = o.matrix_world.copy()
    o.parent = None
    o.matrix_world = mw
    for c in list(o.users_collection):
        c.objects.unlink(o)
    if o.type == "MESH" and o.name != "bubble" and "bubble" not in (o.data.materials[0].name if o.data.materials else ""):
        ref.objects.link(o)
        o.display_type = "WIRE"
        o.hide_select = True
    else:
        bpy.data.objects.remove(o, do_unlink=True)

for o in guns:
    bpy.data.objects.remove(o, do_unlink=True)

# 3. là où le joueur crée son personnage
new_col("3 · Mon personnage")

# 4. lisez-moi
t = bpy.data.texts.new("LISEZ-MOI")
t.write("""KIT PERSONNAGE BRASIER
======================

Taille : 1 carreau de la grille = 1 mètre. Le personnage mesure environ 1,95 m.
Il regarde vers l'axe +Y (comme le modèle de référence en fil de fer).

Les articulations (petites sphères nommées) sont celles que le jeu anime :
  body   : le corps entier (bassin, torse)        head  : la tête
  armL   : bras gauche (épaule -> coude)          foreL : avant-bras gauche + main
  armR   : bras droit ENTIER (il tient l'arme, il est tendu vers l'avant en jeu)
  legL / legR   : cuisses                         shinL / shinR : tibias + pieds
  main_droite_arme : là où l'arme se place dans la main droite

Méthode :
 1. Crée tes pièces dans la collection « 3 · Mon personnage ».
 2. Chaque pièce doit bouger avec la bonne articulation :
    sélectionne la pièce, puis (Maj+clic) l'articulation, puis Ctrl+P > Objet (garder la transformation).
 3. Ne renomme pas les articulations, ne les déplace pas.
 4. Couleurs : un matériau simple (Principled BSDF, couleur de base). Garde peu de matériaux.
 5. Exporte : Fichier > Exporter > glTF 2.0 (.glb), coche « Sélection uniquement » si besoin,
    en sélectionnant les articulations + tes pièces. Envoie le fichier .glb à Claude.
""")
bpy.ops.wm.save_as_mainfile(filepath=OUT)
print("KIT OK", OUT, len(joints.objects), len(ref.objects))
