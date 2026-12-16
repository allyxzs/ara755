#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): o gravador de rolo
de estúdio — carretéis abertos girando, fita pelas cabeças e VU meter;
o GIF gira os carretéis e balança a agulha."""
from PIL import Image, ImageDraw, ImageFont
import math, os

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460


def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()


def carretel(d, cx, cy, r, angulo):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(23, 18, 8),
              outline=(200, 178, 138), width=5)
    d.ellipse([cx - r * 0.68, cy - r * 0.68, cx + r * 0.68, cy + r * 0.68],
              outline=(110, 86, 54), width=14)
    for k in range(3):
        a = angulo + k * 2 * math.pi / 3
        x, y = cx + r * 0.52 * math.cos(a), cy + r * 0.52 * math.sin(a)
        d.ellipse([x - 24, y - 24, x + 24, y + 24], fill=(13, 9, 4),
                  outline=(200, 178, 138), width=3)
    d.ellipse([cx - 13, cy - 13, cx + 13, cy + 13], fill=(200, 178, 138),
              outline=(110, 86, 54), width=3)


def cena(quadro=0):
    img = Image.new("RGB", (W, H), (23, 18, 8))
    d = ImageDraw.Draw(img)
    # deck de madeira escura
    d.rounded_rectangle([26, 20, 794, 440], 16, fill=(58, 47, 34),
                        outline=(13, 9, 4), width=3)
    d.rounded_rectangle([42, 36, 778, 424], 12, fill=(74, 59, 40))
    d.text((410, 66), "ARA 755 · Gravador de APIs", font=fonte(30, True),
           fill=(242, 228, 196), anchor="mm")
    d.text((410, 94), "TRÁFEGO GRAVADO E REPRODUZIDO · 127.0.0.1:7550",
           font=fonte(14), fill=(200, 178, 138), anchor="mm")
    carretel(d, 205, 212, 96, quadro * 0.35)
    carretel(d, 615, 212, 96, quadro * 0.55)
    d.text((205, 328), "F I T A   G R A V A D A", font=fonte(14, True),
           fill=(232, 217, 184), anchor="mm")
    d.text((615, 328), "R E P L A Y", font=fonte(14, True),
           fill=(232, 217, 184), anchor="mm")
    # fita e cabeças
    d.line([(205, 308), (340, 356), (480, 356), (615, 308)],
           fill=(18, 13, 8), width=8)
    for x, rotulo in [(318, "APAGA"), (386, "GRAVA"), (452, "REPRODUZ")]:
        d.rounded_rectangle([x, 342, x + 62, 372], 5, fill=(138, 143, 148),
                            outline=(86, 91, 96), width=2)
        d.text((x + 31, 357), rotulo, font=fonte(11, True), fill=(23, 18, 8),
               anchor="mm")
    # VU meter com agulha
    d.rounded_rectangle([330, 118, 490, 176], 8, fill=(242, 228, 196),
                        outline=(23, 18, 8), width=3)
    for i in range(9):
        x = 346 + i * 16
        d.line([(x, 132), (x, 142 if i < 7 else 148)],
               fill=(179, 57, 46) if i >= 7 else (110, 86, 54), width=2)
    ang = math.radians(-42 + 38 * (0.5 + 0.5 * math.sin(quadro * 0.9)))
    d.line([(410, 168), (410 + 44 * math.sin(ang), 168 - 44 * math.cos(ang))],
           fill=(179, 57, 46), width=3)
    d.text((410, 164), "VU", font=fonte(12, True), fill=(58, 47, 34), anchor="mm")
    # transporte + placar
    d.ellipse([70, 384, 92, 406], fill=(179, 57, 46))
    d.text((104, 395), "REC", font=fonte(16, True), fill=(232, 217, 184), anchor="lm")
    d.polygon([(170, 384), (170, 406), (192, 395)], fill=(232, 217, 184))
    d.text((202, 395), "PLAY", font=fonte(16, True), fill=(232, 217, 184), anchor="lm")
    d.rectangle([282, 384, 304, 406], fill=(232, 217, 184))
    d.text((314, 395), "STOP", font=fonte(16, True), fill=(232, 217, 184), anchor="lm")
    d.text((410, 395), "2 iguais · 3 divergentes · 1 ausente · 1 nova · 7 segredos mascarados",
           font=fonte(15), fill=(200, 178, 138), anchor="mm")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(quadro=5).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(14)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=180, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
