# Imágenes de prueba para la migración a Rust

Todos los archivos fueron generados con datos sintéticos.

| Archivo | Entrada | Resultado esperado |
| --- | --- | --- |
| `01-orientacion-gps.jpg` | JPEG de 48 × 32 con orientación EXIF 6, GPS, autor, XMP, perfil ICC sRGB y comentario. | JPEG de 32 × 48. Arriba quedan azul y rojo, abajo amarillo y verde. Comprobar los colores lejos de los bordes y admitir diferencias por compresión. Los metadatos de origen desaparecen. |
| `02-paleta-alfa.png` | PNG indexado de 3 × 2 con transparencia total y parcial, texto de autor y XMP. | Las filas decodificadas como RGBA son rojo con alfa 0, verde con alfa 128 y azul opaco, seguidas de azul opaco, rojo con alfa 0 y verde con alfa 128. El texto de autor y XMP desaparecen. |
| `03-animado.png` | APNG con un fotograma rojo y otro azul. | Informar que la animación no está soportada y omitir la salida. |
| `04-animado.webp` | WebP con un fotograma rojo y otro azul. | Informar que la animación no está soportada y omitir la salida. |
| `05-danado.jpg` | Archivo de texto con extensión JPEG. | Informar el error de lectura y omitir la salida. |
| `06-estatico.webp` | WebP de 8 × 6 con alfa 64 en la mitad izquierda y 255 en la derecha, EXIF y XMP. | Conservar dimensiones y canal alfa. EXIF y XMP desaparecen. |

Al procesar la carpeta completa con los valores predeterminados y una salida vacía, se esperan `clean001.jpg`, `clean002.png` y `clean006.webp`. El resumen indica tres archivos procesados y tres errores. El proceso termina con código `1`.
