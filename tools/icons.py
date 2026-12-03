"""Icônes des pouvoirs des nouveaux personnages (traits blancs, même style que les autres)."""
from PIL import Image, ImageDraw
import math, sys

S = 384          # dessin à 4x puis réduction
W = 26           # épaisseur du trait (à 4x)

def new():
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)

def line(d, pts, closed=False):
    if closed:
        pts = pts + [pts[0], pts[1]]
    d.line(pts, fill="white", width=W, joint="curve")
    for p in (pts if not closed else []):
        pass
    for p in (pts[:1] + pts[-1:]) if not closed else []:
        d.ellipse([p[0] - W / 2, p[1] - W / 2, p[0] + W / 2, p[1] + W / 2], fill="white")

def save(im, name):
    im.resize((96, 96), Image.LANCZOS).save(f"{sys.argv[1]}/{name}.png")

# Tempête : éclair
im, d = new()
line(d, [(220, 40), (120, 210), (200, 210), (150, 344), (276, 160), (194, 160), (240, 40)], closed=True)
save(im, "abil_tempete")
# Orage : nuage + éclair
im, d = new()
d.arc([70, 90, 190, 210], 90, 280, fill="white", width=W)
d.arc([140, 50, 280, 190], 180, 360, fill="white", width=W)
d.arc([220, 100, 330, 210], 250, 90, fill="white", width=W)
line(d, [(130, 210), (280, 210)])
line(d, [(205, 230), (170, 290), (215, 290), (180, 350)])
save(im, "ult_tempete")
# Charge : rocher qui fonce
im, d = new()
cx, cy, r = 230, 192, 95
pts = [(cx + r * math.cos(a), cy + r * math.sin(a)) for a in [i * math.pi / 3 + 0.3 for i in range(6)]]
line(d, pts, closed=True)
for y, x0 in [(140, 40), (192, 20), (244, 40)]:
    line(d, [(x0, y), (x0 + 70, y)])
save(im, "abil_golem")
# Séisme : sol fissuré et ondes
im, d = new()
line(d, [(40, 250), (150, 250), (180, 210), (205, 270), (230, 230), (344, 230)])
d.arc([92, 120, 292, 320], 200, 340, fill="white", width=W)
d.arc([40, 60, 344, 360], 210, 330, fill="white", width=W)
save(im, "ult_golem")
# Passe-ombre : silhouette qui se téléporte (traits + cercle)
im, d = new()
d.ellipse([200, 120, 344, 264], outline="white", width=W)
for i, x in enumerate([40, 100, 150]):
    rr = 18 + i * 8
    d.ellipse([x - rr, 192 - rr, x + rr, 192 + rr], fill="white")
save(im, "abil_spectre")
# Forme spectrale : fantôme
im, d = new()
pts = [(100, 330), (100, 170)]
d.arc([100, 50, 284, 290], 180, 360, fill="white", width=W)
line(d, [(100, 168), (100, 330), (146, 296), (192, 330), (238, 296), (284, 330), (284, 168)])
d.ellipse([140, 150, 172, 190], fill="white")
d.ellipse([212, 150, 244, 190], fill="white")
save(im, "ult_spectre")
# Morsure : goutte de sang
im, d = new()
d.arc([102, 150, 282, 330], -20, 200, fill="white", width=W)
line(d, [(108, 205), (192, 50), (276, 205)])
save(im, "abil_vampire")
# Nuée : chauve-souris
im, d = new()
line(d, [(192, 150), (150, 120), (40, 140), (90, 180), (80, 240), (150, 210), (192, 260), (234, 210), (304, 240), (294, 180), (344, 140), (234, 120)], closed=True)
d.polygon([(170, 140), (175, 112), (186, 136), (198, 136), (209, 112), (214, 140)], fill="white")
save(im, "ult_vampire")
