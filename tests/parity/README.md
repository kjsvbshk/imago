# Prueba de paridad con el script de referencia

Compara los índices de rampa de IMAGO con los de `docs/reference/load_grid.py` (OpenCV).

```
pip install opencv-python numpy pillow
cargo test -p imago-cli -- --ignored parity --nocapture
```

Resultado (2026-12-15, `tests/fixtures/mona-lisa.jpg`, 160×100):

| Medición | Resultado | Umbral |
|---|---|---|
| Etapas tras el reescalado (color, CLAHE, normalización, gamma, rampa) | **99.88 %** exacta | ≥ 99 % |
| Proceso completo, coincidencia exacta | **83.54 %** | ≥ 80 % |
| Proceso completo, diferencia ≤ 1 nivel | **98.74 %** | ≥ 98 % |

La diferencia del proceso completo viene solo del reescalado: el script amplía la imagen
(×2.24 en este caso) a un lienzo de píxeles y después la reduce; IMAGO reduce una sola vez por
área desde la imagen original, sin el desenfoque intermedio. El CLAHE de IMAGO coincide bit a
bit con `cv2.createCLAHE` (ver el test `clahe_matches_opencv_when_only_one_side_is_multiple`).
