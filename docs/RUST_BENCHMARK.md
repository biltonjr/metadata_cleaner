# Comparación de metaclean con el CLI de Python

## Cómo se midió

- Linux x86-64 con un Intel Core i5-8250U. Python 3.12.3 con Pillow 12.2.0, Rust 1.98.1 compilado en modo release y GNU time 1.10 para medir el pico de memoria residente (RSS) de cada ejecución.
- Tres imágenes sintéticas de 1536 × 1024 por formato, con textura, gradientes y formas. Los lotes PNG y WebP incluyen transparencia. Se usó calidad 95 y se descartó una corrida de calentamiento por CLI y formato. Las tres corridas medidas se alternaron entre Python y Rust con carpetas de salida nuevas.
- Entrada y salida en `/tmp` sobre `tmpfs`. El tiempo incluye el flujo completo del CLI, con la compresión y escritura propias de cada implementación. Las cifras describen este equipo y corpus, sin extrapolar a fotos reales ni a destinos en disco.

El commit `3e6c351` conserva los dos CLI y el script original. Para repetir la comparación en Linux, usa Python 3.10 o superior, Pillow y GNU time. Si GNU time está fuera del `PATH`, indica la ruta absoluta con `GNU_TIME`.

```bash
git worktree add --detach ../metaclean-benchmark 3e6c351
cd ../metaclean-benchmark
cargo build --release --locked
python3 -B benchmarks/compare_clis.py
```

## Lotes estáticos

El tiempo y el RSS son las medianas de tres corridas. El tamaño corresponde a la suma de las tres copias. El error RGB es el promedio absoluto por canal, con valores de 0 a 255, tras componer cada imagen sobre fondo blanco. Los pares de valores se muestran en orden Python / Rust.

| Formato | Tiempo (s) | Pico RSS (MiB) | Tamaño (KiB) | Error RGB |
| --- | ---: | ---: | ---: | ---: |
| JPEG | 2,70 / 0,27 | 257,8 / 10,1 | 1167,1 / 1318,9 | 0,891 / 0,884 |
| PNG | 12,65 / 0,16 | 282,2 / 19,3 | 4235,8 / 6017,8 | 0 / 0 |
| WebP | 8,18 / 3,36 | 311,4 / 27,4 | 678,8 / 691,3 | 1,050 / 0,937 |

Rust tardó aproximadamente 9,9 veces menos en JPEG, 78 en PNG y 2,4 en WebP. El pico de memoria fue entre 91 % y 96 % menor. Las salidas crecieron 13,0 % en JPEG, 42,1 % en PNG y 1,8 % en WebP.

Ambos CLI conservaron el canal alfa en las imágenes estáticas. La inspección a tamaño de píxel de un recorte por formato no mostró diferencias visuales marcadas. Pillow confirmó que las salidas estáticas carecían de EXIF, perfiles ICC, XMP, comentarios, bloques Photoshop y texto PNG en los campos inspeccionados. La calidad numérica 95 representa un ajuste de cada codificador y el error medido permite comparar sus resultados en este corpus.

## Lote con casos de referencia

| Caso | Python | Rust |
| --- | --- | --- |
| JPEG con orientación EXIF 6 | La salida quedó en 48 × 32 y perdió la orientación visible. | La salida quedó derecha, en 32 × 48. |
| PNG indexado con transparencia | Los seis píxeles quedaron negros y opacos. | Conservó los seis valores RGBA, incluido el alfa parcial. |
| APNG y WebP animado | Escribió ambos con un solo fotograma. | Reportó la animación y omitió ambas salidas. |
| Archivo con extensión JPEG dañado | Reportó el error, pero el lote terminó con código `0`. | Reportó el error, continuó con el WebP siguiente y terminó con código `1`. |

## Decisión para la fase de distribución

El lote estático y el lote de referencia respaldan pasar al empaquetado. Si el tamaño de las copias importa para la distribución, el ajuste con mayor margen es la compresión PNG. Conviene medir un nivel mayor en fotos e imágenes reales y comprobar cuánto tiempo añade.
