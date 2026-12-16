"""Script de referencia (reconstruido del video "Coded by Dexe").

Uso: python load_grid.py foto.jpg salida.png
Requiere: pip install opencv-python numpy pillow
Sirve para comparar la salida del motor de IMAGO (paridad visual y de índices).
"""
import sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

RAMP = " .:-=+*xoa0#%@"      # rampa "clásico" del mockup
COLS, ROWS = 160, 100
CW, CH = 7, 13
W, H = COLS * CW, ROWS * CH
Y_ALIGN = 0.3


def load_grid(path):
    img = cv2.imread(path)
    h, w = img.shape[:2]
    s = max(W / w, H / h)
    img = cv2.resize(img, (int(w * s + 0.5), int(h * s + 0.5)), interpolation=cv2.INTER_AREA)
    y0 = int((img.shape[0] - H) * Y_ALIGN)
    x0 = (img.shape[1] - W) // 2
    img = img[y0:y0 + H, x0:x0 + W]
    small = cv2.resize(img, (COLS, ROWS), interpolation=cv2.INTER_AREA)

    hsv = cv2.cvtColor(small, cv2.COLOR_BGR2HSV).astype(np.float32)
    hsv[..., 1] = np.clip(hsv[..., 1] * 1.25, 0, 255)
    hsv[..., 2] = cv2.createCLAHE(2.0, (8, 8)).apply(hsv[..., 2].astype(np.uint8))
    hsv[..., 2] = np.clip(hsv[..., 2] * 1.3 + 25, 0, 255)
    color = cv2.cvtColor(hsv.astype(np.uint8), cv2.COLOR_HSV2RGB)

    gray = cv2.createCLAHE(2.5, (8, 8)).apply(cv2.cvtColor(small, cv2.COLOR_BGR2GRAY))
    lum = gray.astype(np.float32) / 255
    lum = (lum - lum.min()) / (lum.max() - lum.min() + 1e-6)
    chars = np.clip((lum ** 0.8 * (len(RAMP) - 1)).round().astype(int), 0, len(RAMP) - 1)
    return chars, color


def render(chars, color, out):
    font = ImageFont.truetype("consola.ttf", 12)
    canvas = Image.new("RGB", (W, H), "black")
    d = ImageDraw.Draw(canvas)
    for y in range(ROWS):
        for x in range(COLS):
            c = RAMP[chars[y, x]]
            if c != " ":
                d.text((x * CW, y * CH), c, font=font, fill=tuple(int(v) for v in color[y, x]))
    canvas.save(out)


if __name__ == "__main__":
    render(*load_grid(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else "ascii.png")
