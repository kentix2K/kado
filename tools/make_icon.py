# Icône de Kado : papier quadrillé, tampon rouge, trait d'encre. Lancé une fois, hors du build.
from PIL import Image, ImageDraw

S = 1440
im = Image.new("RGB", (S, S), "#faf5e6")
d = ImageDraw.Draw(im)
for i in range(1, 6):
    p = i * S // 6
    d.line((p, 0, p, S), fill="#ddd6c0", width=8)
    d.line((0, p, S, p), fill="#ddd6c0", width=8)
d.ellipse((270, 270, 1170, 1170), outline="#c8321f", width=120)
d.rounded_rectangle((560, 480, 880, 960), 40, fill="#26377a")
for n, s in ((2, 120), (3, 180)):
    im.resize((s, s), Image.LANCZOS).save(f"crates/app-mobile/ios/AppIcon60x60@{n}x.png")
