# Guía de Contribución

¡Gracias por tu interés en contribuir a Metadata Cleaner! 🎉

## Cómo contribuir

### Reportar bugs

Si encuentras un bug:

1. Verifica que no exista ya un issue reportando el mismo problema
2. Abre un nuevo issue con:
   - Descripción clara del problema
   - Pasos para reproducir
   - Comportamiento esperado vs actual
   - Versión de Python y del paquete
   - Sistema operativo

### Sugerir mejoras

Para sugerir nuevas funcionalidades:

1. Abre un issue describiendo:
   - Qué funcionalidad te gustaría ver
   - Por qué sería útil
   - Ejemplos de uso

### Pull Requests

#### Proceso

1. Fork el repositorio
2. Crea una rama desde `main`:
   ```bash
   git checkout -b feature/nombre-descriptivo
   ```
3. Realiza tus cambios
4. Asegúrate de que el código funciona
5. Commit con mensajes descriptivos:
   ```bash
   git commit -m "Add: descripción clara del cambio"
   ```
6. Push a tu fork:
   ```bash
   git push origin feature/nombre-descriptivo
   ```
7. Abre un Pull Request

#### Guía de estilo

- Usa nombres de variables descriptivos en español
- Añade docstrings a funciones y clases
- Mantén líneas menores a 100 caracteres cuando sea posible
- Usa type hints cuando sea apropiado

#### Convenciones de commit

- `Add:` para nuevas funcionalidades
- `Fix:` para corrección de bugs
- `Update:` para actualizaciones de código existente
- `Docs:` para cambios en documentación
- `Test:` para añadir o modificar tests

### Testing

Antes de enviar un PR:

1. Prueba tu código manualmente
2. Verifica que no rompe funcionalidad existente
3. Si es posible, añade tests automatizados

### Código de conducta

- Sé respetuoso y constructivo
- Acepta críticas constructivas
- Enfócate en lo mejor para el proyecto
- Ayuda a otros contribuidores

## Áreas donde necesitamos ayuda

- 🧪 Tests automatizados (pytest)
- 📚 Mejorar documentación
- 🌍 Traducciones a otros idiomas
- 🎨 Interfaz gráfica (GUI)
- ⚡ Optimización de rendimiento
- 🔧 Soporte para más formatos de imagen
- 🐛 Corrección de bugs

## Desarrollo local

```bash
# Clonar tu fork
git clone https://github.com/xBiltTom/metadata-cleaner.git
cd metadata-cleaner

# Crear entorno virtual
python -m venv venv
source venv/bin/activate  # Windows: venv\Scripts\activate

# Instalar en modo desarrollo
pip install -e .

# Instalar herramientas de desarrollo (opcional)
pip install black flake8 pytest
```

## Preguntas

Si tienes preguntas sobre cómo contribuir:

- Abre un issue con la etiqueta "question"
- Revisa issues existentes
- Contacta a los mantenedores

¡Esperamos tu contribución! 🚀
