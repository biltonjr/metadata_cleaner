# Assets del Proyecto

Esta carpeta contiene recursos visuales para la documentación del proyecto.

## Contenido Planeado

### Demo y Screenshots

- `demo.gif` - Animación demostrando el uso de la herramienta (próximamente)
- `screenshot-cli.png` - Captura de pantalla del CLI en acción
- `screenshot-before-after.png` - Comparación visual de metadatos antes/después

### Logos e Iconos

- `logo.png` - Logo del proyecto (si se diseña)
- `icon.ico` - Icono para aplicaciones

## Cómo Contribuir Assets

Si quieres contribuir recursos visuales:

1. Asegúrate de que sean de tu propiedad o tengan licencia compatible (MIT, CC0, etc.)
2. Optimiza las imágenes antes de subirlas:
   - PNG: usa TinyPNG o similar
   - GIF: mantén bajo 2MB si es posible
3. Nombra los archivos descriptivamente
4. Actualiza este README con la descripción

## Crear un Demo GIF

Para crear el `demo.gif`:

```bash
# Opción 1: Usar ScreenToGif (Windows)
# https://www.screentogif.com/

# Opción 2: Usar ffmpeg (todos los OS)
ffmpeg -i input.mp4 -vf "fps=10,scale=800:-1:flags=lanczos" -c:v gif demo.gif

# Opción 3: Usar asciinema (terminal)
asciinema rec demo.cast
```

## Ejemplo de Screenshot

Para capturar screenshots de terminal con buen aspecto:

**Windows PowerShell:**
- Usa Windows Terminal con tema bonito
- Fuente: Cascadia Code, Fira Code, o JetBrains Mono
- Esquema de colores: One Dark, Dracula, o Nord

**Comando de ejemplo:**
```bash
python -m metadata_cleaner ./ejemplos/originales ./ejemplos/limpias
```

## Notas

- Todos los assets deben estar optimizados para web
- Mantén los archivos bajo 1MB cuando sea posible
- Usa formatos modernos: WebP para imágenes, GIF/MP4 para animaciones
- Incluye versiones en alta resolución si es necesario

---

**Última actualización:** Febrero 2026
