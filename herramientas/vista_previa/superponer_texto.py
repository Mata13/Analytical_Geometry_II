"""Pinta los textos registrados por `registro.rs` sobre cada cuadro PNG.

Uso:  python3 superponer_texto.py <carpeta>
Lee cada cNNNN.json y escribe el texto sobre cNNNN.png con Liberation Sans
(mismas medidas que Arial, la fuente que usa plotters en Windows).
"""
import glob
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

FUENTE = "/usr/share/fonts/truetype/liberation/LiberationSans-%s.ttf"
_cache = {}


def fuente(tam, negrita):
    clave = (round(tam), negrita)
    if clave not in _cache:
        _cache[clave] = ImageFont.truetype(FUENTE % ("Bold" if negrita else "Regular"), round(tam))
    return _cache[clave]


for ruta_json in sorted(glob.glob(os.path.join(sys.argv[1], "c*.json"))):
    ruta_png = ruta_json[:-4] + "png"
    imagen = Image.open(ruta_png).convert("RGBA")
    capa = Image.new("RGBA", imagen.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(capa)
    for t in json.load(open(ruta_json)):
        f = fuente(t["s"], t["b"])
        x, y = t["x"], t["y"]
        izq, _, der, _ = d.textbbox((0, 0), t["t"], font=f, anchor="la")
        ancho, alto = der - izq, t["s"]
        # Mismo anclaje que plotters: (l|c|r, t|c|b)
        if t["h"] == "c":
            x -= ancho / 2
        elif t["h"] == "r":
            x -= ancho
        if t["v"] == "c":
            y -= alto / 2
        elif t["v"] == "b":
            y -= alto
        r, g, b, a = t["c"]
        d.text((x, y), t["t"], font=f, fill=(r, g, b, int(255 * a)), anchor="la")
    Image.alpha_composite(imagen, capa).convert("RGB").save(ruta_png)
