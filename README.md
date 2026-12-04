<div align="center">

# 🔒 Metadata Cleaner

### Elimina completamente todos los metadatos de tus imágenes

[![Python Version](https://img.shields.io/badge/python-3.8%2B-blue.svg)](https://www.python.org/downloads/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Code style: black](https://img.shields.io/badge/code%20style-black-000000.svg)](https://github.com/psf/black)
[![GitHub Issues](https://img.shields.io/github/issues/xBiltTom/metadata-cleaner)](https://github.com/xBiltTom/metadata-cleaner/issues)
[![GitHub Stars](https://img.shields.io/github/stars/xBiltTom/metadata-cleaner?style=social)](https://github.com/xBiltTom/metadata-cleaner/stargazers)

**Herramienta forense de código abierto para eliminar metadatos de imágenes mediante reconstrucción pixel a pixel**

[Inicio Rápido](#-instalación) • [Documentación](#-uso) • [Ejemplos](examples/) • [Contribuir](CONTRIBUTING.md) • [Reportar Issue](https://github.com/xBiltTom/metadata-cleaner/issues)

![Demo](docs/assets/demo.gif)
*Demo próximamente - Contribuciones bienvenidas*

</div>

---

## ❓ ¿Por qué Metadata Cleaner?

Las imágenes digitales contienen metadatos ocultos que pueden revelar:
- 📍 **Tu ubicación exacta** (coordenadas GPS)
- 📷 **Qué cámara usaste** (modelo, serial)
- 🕐 **Cuándo tomaste la foto** (fecha y hora exactas)
- 💻 **Qué software usaste** (Photoshop, Lightroom, etc.)
- 👤 **Tu nombre** (copyright, autor)

**Otras herramientas solo eliminan tags específicos** dejando rastros residuales. **Metadata Cleaner reconstruye tus imágenes desde cero**, pixel por pixel, garantizando **eliminación forense completa**.

### Antes y Después

```diff
- foto_original.jpg
  • GPS: 40.7128° N, 74.0060° W (Nueva York)
  • Camera: iPhone 13 Pro
  • Software: Photos 7.0
  • Author: Juan Pérez
  • Date: 2026-02-10 14:32:15

+ clean001.jpg
  • Sin metadatos ✅
  • Solo datos de píxeles
  • Privacidad protegida
```

## 🎯 Objetivo

**Metadata Cleaner** es una herramienta de seguridad y privacidad diseñada para eliminar de forma exhaustiva todos los metadatos incrustados en archivos de imagen, incluyendo:

- 📍 **EXIF**: Datos de cámara, GPS, fecha/hora, configuración
- 📝 **IPTC**: Información de copyright, autor, descripción
- 🏷️ **XMP**: Metadatos extendidos de Adobe
- 🎨 **ICC Profiles**: Perfiles de color
- 💬 **Comentarios**: Anotaciones y texto embebido

A diferencia de otras herramientas que solo eliminan tags específicos, Metadata Cleaner utiliza una técnica de **reconstrucción pixel a pixel** que garantiza la eliminación total de cualquier rastro de metadatos.

## ✨ Características

- ✅ **Limpieza forense completa**: Reconstruye imágenes desde cero usando solo datos de píxeles
- ✅ **Múltiples formatos**: JPEG, PNG, WebP
- ✅ **Procesamiento por lotes**: Procesa carpetas completas de forma automática
- ✅ **Verificación automática**: Comprueba que no queden metadatos residuales
- ✅ **Renombrado inteligente**: Asigna nombres secuenciales para mayor privacidad
- ✅ **Control de calidad**: Ajuste fino de compresión JPEG (1-100)
- ✅ **Manejo de transparencias**: Conversión adecuada para formatos sin canal alpha

## 🏆 Metadata Cleaner vs Competencia

| Característica | Metadata Cleaner | ExifTool | Online Tools |
|---|:---:|:---:|:---:|
| **Privacidad** | ✅ 100% local | ✅ Local | ❌ Subes fotos a servidor |
| **Fácil de usar** | ✅ 1 comando | ⚠️ Requiere terminal | ✅ Drag & drop |
| **Open Source** | ✅ MIT | ✅ Perl Artistic | ❌ Propietario |
| **Limpieza forense** | ✅ Reconstrucción pixel a pixel | ⚠️ Elimina tags | ⚠️ Básico |
| **Python** | ✅ Sí | ❌ Perl | ❌ N/A |
| **Batch ilimitado** | ✅ Sí | ✅ Sí | ⚠️ Con límites |
| **Verificación** | ✅ Automática | ⚠️ Manual | ❌ No |
| **API Python** | ✅ Sí | ❌ No | ❌ No |

## 🚀 Instalación

### Probar el CLI en Rust

Desde la raíz del repositorio puedes compilar y ejecutar `metaclean` con Cargo.

```bash
cargo run --locked -- --help
cargo run --locked -- ./fotos_originales ./fotos_limpias
```

El alias `metadata-cleaner` de Rust acepta los mismos argumentos. El CLI conserva las salidas que ya existen y reporta cada conflicto en el resumen del lote. Consulta el [contrato de migración](docs/RUST_MIGRATION.md) para ver los códigos de salida.

### Instalar el CLI de Python

Con [uv](https://docs.astral.sh/uv/getting-started/installation/) instalado, ejecuta desde la raíz del repositorio:

```bash
uv tool install .
```

Una vez instalado, usa `metadata-cleaner` desde cualquier carpeta. Si la terminal no encuentra el comando, ejecuta `uv tool update-shell` y abre una nueva terminal.

### Generar un paquete instalable

Desde la raíz del repositorio, ejecuta `uv build` para generar el wheel y el paquete fuente en `dist/`. Puedes compartir el archivo `.whl` e instalarlo con su ruta.

```bash
uv tool install ./dist/metadata_cleaner-1.0.0-py3-none-any.whl
```

## 📖 Uso

### Línea de comandos

#### Uso básico

```bash
metadata-cleaner <carpeta_entrada> <carpeta_salida>
```

#### Ejemplos prácticos

```bash
# Ejemplo 1: Limpieza básica
metadata-cleaner ./fotos_originales ./fotos_limpias

# Ejemplo 2: Con prefijo personalizado
metadata-cleaner ./vacaciones ./vacaciones_clean foto

# Ejemplo 3: Con calidad JPEG ajustada (90%)
metadata-cleaner ./originales ./output img 90

# Ejemplo 4: Alta calidad (98%)
metadata-cleaner ./profesional ./profesional_clean pro 98
```

#### Parámetros

| Parámetro | Descripción | Requerido | Default |
|-----------|-------------|-----------|---------|
| `carpeta_entrada` | Ruta con imágenes originales | ✅ | - |
| `carpeta_salida` | Ruta para imágenes limpias | ✅ | - |
| `prefijo` | Prefijo para nombres de archivo | ❌ | `clean` |
| `calidad` | Calidad JPEG y WebP (1-100) | ❌ | `95` |

### Uso como biblioteca Python

Para importar Metadata Cleaner en tus propios scripts, instálalo en el entorno Python de tu proyecto con `python -m pip install /ruta/al/metadata_cleaner`.

```python
from metadata_cleaner import eliminar_metadatos_forense

# Limpieza básica
procesados, errores = eliminar_metadatos_forense(
    carpeta_entrada="./originales",
    carpeta_salida="./limpias"
)

# Con parámetros personalizados
procesados, errores = eliminar_metadatos_forense(
    carpeta_entrada="./fotos",
    carpeta_salida="./output",
    prefijo="foto",
    calidad=90
)

print(f"Procesados: {procesados}, Errores: {errores}")
```

## 🔬 Cómo funciona

Metadata Cleaner utiliza un enfoque de **doble limpieza**:

1. **Reconstrucción pixel a pixel**: 
   - Extrae únicamente los datos de píxeles de la imagen original
   - Crea una imagen completamente nueva desde cero
   - No copia ningún metadato del archivo original

2. **Buffer intermedio**:
   - Guarda la imagen en memoria antes del archivo final
   - Recarga desde el buffer para garantizar limpieza
   - Aplica configuraciones de guardado sin metadatos

3. **Verificación automática**:
   - Comprueba que no existan tags EXIF residuales
   - Alerta sobre cualquier metadato encontrado

### Diagrama de flujo

```
Imagen Original
    ↓
[Extracción de píxeles]
    ↓
[Nueva imagen vacía]
    ↓
[Aplicación de píxeles]
    ↓
[Conversión de formato]
    ↓
[Buffer en memoria]
    ↓
[Recarga sin metadatos]
    ↓
[Verificación]
    ↓
Imagen Limpia ✅
```

## 📊 Formatos soportados

| Formato | Lectura | Escritura | Notas |
|---------|---------|-----------|-------|
| JPEG/JPG | ✅ | ✅ | Control de calidad 1-100 |
| PNG | ✅ | ✅ | Compresión optimizada nivel 9 |
| WebP | ✅ | ✅ | Soporte completo |

## 🎓 Ejemplos de uso

### Caso de uso 1: Publicar fotos en redes sociales

```bash
# Elimina GPS y datos de cámara antes de publicar
python -m metadata_cleaner ./vacaciones_2024 ./para_publicar vacaciones
```

### Caso de uso 2: Venta de productos online

```bash
# Limpia fotos de productos para e-commerce
python -m metadata_cleaner ./productos_raw ./productos_web producto 95
```

### Caso de uso 3: Documentación profesional

```bash
# Alta calidad para documentos técnicos
python -m metadata_cleaner ./capturas ./documentacion doc 98
```

### Caso de uso 4: Compresión y limpieza

```bash
# Reduce tamaño y elimina metadatos
python -m metadata_cleaner ./originales_pesadas ./optimizadas opt 85
```

## 🛡️ Casos de uso de seguridad

- **Protección de privacidad**: Elimina coordenadas GPS de fotos
- **Anonimización**: Remueve información de autoría y copyright
- **Forense digital**: Limpieza de evidencia digital para compartir
- **Cumplimiento GDPR**: Elimina datos personales de imágenes
- **Whistleblowing**: Protección de fuentes en periodismo investigativo

## 🤝 Contribuir

¡Las contribuciones son bienvenidas! Si quieres mejorar Metadata Cleaner:

1. Haz fork del proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

### Guía de desarrollo

```bash
# Clonar el repositorio
git clone https://github.com/xBiltTom/metadata-cleaner.git
cd metadata-cleaner

# Crear entorno virtual
python -m venv venv
source venv/bin/activate  # En Windows: venv\Scripts\activate

# Instalar en modo desarrollo
pip install -e .

# Ejecutar pruebas (cuando estén disponibles)
pytest

# Verificar estilo de código
black metadata_cleaner/
flake8 metadata_cleaner/
```

## 📋 Roadmap

- [ ] Soporte para TIFF y BMP
- [ ] Interfaz gráfica (GUI)
- [ ] Procesamiento paralelo/multithreading
- [ ] Suite de pruebas automatizadas
- [ ] Análisis detallado de metadatos antes de limpiar
- [ ] Modo de preservación selectiva (mantener solo ciertos campos)
- [ ] Integración con servicios cloud

## ⚠️ Advertencias

- **Proceso irreversible**: Los metadatos eliminados no se pueden recuperar
- **Haz backup**: Siempre mantén copias de las imágenes originales
- **Pérdida de calidad**: La conversión JPEG puede reducir calidad (usa valores altos 90-98)
- **Compatibilidad**: Algunas aplicaciones pueden requerir metadatos específicos

## 📄 Licencia

Este proyecto está licenciado bajo la Licencia MIT - ver el archivo [LICENSE](LICENSE) para más detalles.

## 👥 Autores

- **Metadata Cleaner Contributors** - *Desarrollo inicial*

## 🙏 Agradecimientos

- [Pillow](https://python-pillow.org/) - Biblioteca de procesamiento de imágenes
- [piexif](https://github.com/hMatoba/Piexif) - Manejo de datos EXIF
- Comunidad de código abierto


**⭐ Si este proyecto te resulta útil, considera darle una estrella en GitHub!**

**🔐 Protege tu privacidad - Limpia tus metadatos**
