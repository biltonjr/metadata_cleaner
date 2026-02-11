#!/usr/bin/env python3
"""
Script para verificar que Metadata Cleaner está correctamente instalado
"""
import sys

def verificar_instalacion():
    """Verifica que el paquete esté correctamente instalado"""
    print("🔍 Verificando instalación de Metadata Cleaner...\n")
    
    # Verificar Python
    print(f"✅ Python: {sys.version}")
    
    # Verificar import del paquete
    try:
        import metadata_cleaner
        print(f"✅ Paquete importado: metadata_cleaner v{metadata_cleaner.__version__}")
    except ImportError as e:
        print(f"❌ Error importando paquete: {e}")
        print("\n💡 Ejecuta: pip install -e .")
        return False
    
    # Verificar dependencias
    try:
        import PIL
        print(f"✅ Pillow: {PIL.__version__}")
    except ImportError:
        print("❌ Pillow no encontrado")
        return False
    
    try:
        import piexif
        print(f"✅ piexif: {piexif.VERSION}")
    except ImportError:
        print("❌ piexif no encontrado")
        return False
    
    # Verificar funciones
    try:
        from metadata_cleaner import eliminar_metadatos_forense, verificar_limpieza
        print("✅ Funciones principales disponibles")
    except ImportError as e:
        print(f"❌ Error importando funciones: {e}")
        return False
    
    print("\n" + "="*60)
    print("🎉 ¡Instalación correcta! Metadata Cleaner está listo para usar.")
    print("="*60)
    print("\n📚 Uso:")
    print("  python -m metadata_cleaner <entrada> <salida>")
    print("\n💡 Ayuda:")
    print("  python -m metadata_cleaner")
    print("\n📖 Ejemplos:")
    print("  cd examples && python uso_biblioteca.py")
    
    return True


if __name__ == "__main__":
    exito = verificar_instalacion()
    sys.exit(0 if exito else 1)
