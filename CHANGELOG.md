# Changelog

Todos los cambios notables de este proyecto serán documentados en este archivo.

El formato está basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.0.0/),
y este proyecto adhiere a [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-02-11

### Agregado
- 🎉 Versión inicial del proyecto
- ✨ Limpieza forense de metadatos mediante reconstrucción pixel a pixel
- 📁 Soporte para formatos JPEG, PNG y WebP
- 🔄 Procesamiento por lotes de carpetas completas
- ✅ Verificación automática de limpieza
- 🎨 Manejo inteligente de transparencias
- ⚙️ Control de calidad JPEG configurable (1-100)
- 📝 Renombrado secuencial de archivos
- 📚 Documentación completa en README.md
- 📘 Documentación técnica en docs/TECHNICAL.md
- 🤝 Guía de contribución en CONTRIBUTING.md
- 💡 Ejemplos de uso en examples/
- 📦 Configuración de paquete Python (setup.py)
- 🔧 Interfaz CLI mediante python -m metadata_cleaner
- 📋 Licencia MIT
- 🚫 .gitignore configurado

### Características técnicas
- Reconstrucción completa de imagen sin copiar metadatos
- Buffer intermedio para garantizar limpieza
- Conversión automática de modos de color
- Optimización de compresión activada
- Manejo robusto de errores por archivo
- Estadísticas de procesamiento
- Nombres de archivo secuenciales para privacidad

## [Unreleased]

### Por hacer
- [ ] Tests automatizados con pytest
- [ ] Soporte para formatos TIFF y BMP
- [ ] Interfaz gráfica (GUI)
- [ ] Procesamiento paralelo/multithreading
- [ ] Análisis de metadatos antes de limpiar
- [ ] Modo de preservación selectiva
- [ ] Barra de progreso detallada
- [ ] Integración con servicios cloud
- [ ] Soporte para RAW (CR2, NEF, ARW, etc.)
- [ ] Traducción a inglés
- [ ] Documentación en formato Sphinx
- [ ] CI/CD con GitHub Actions
- [ ] Publicación en PyPI

---

Formato del changelog:
- `Agregado` para nuevas funcionalidades
- `Cambiado` para cambios en funcionalidad existente
- `Deprecado` para funcionalidades que se eliminarán
- `Eliminado` para funcionalidades eliminadas
- `Corregido` para corrección de bugs
- `Seguridad` para vulnerabilidades

