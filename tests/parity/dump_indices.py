"""Vuelca los índices de rampa del script de referencia como CSV.

Uso: python dump_indices.py <imagen> <cols> <rows> <salida.csv> [small.png]

Si se da small.png, guarda ahí la imagen ya reducida a cols×rows por el script
(para comparar las etapas posteriores al reescalado por separado).
"""
import os
import sys

import cv2

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", "docs", "reference"))
import load_grid as ref  # noqa: E402

img, cols, rows, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
ref.COLS, ref.ROWS = cols, rows
ref.W, ref.H = cols * ref.CW, rows * ref.CH
small_out = sys.argv[5] if len(sys.argv) > 5 else None
if small_out:
    _resize = cv2.resize

    def _spy(src, size, *a, **k):
        res = _resize(src, size, *a, **k)
        if tuple(size) == (cols, rows):
            cv2.imwrite(small_out, res)
        return res

    cv2.resize = _spy
chars, _ = ref.load_grid(img)
with open(out, "w") as f:
    f.write("\n".join(",".join(str(int(v)) for v in row) for row in chars))
