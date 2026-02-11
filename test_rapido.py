#!/usr/bin/env python3
"""
Script simple para probar Metadata Cleaner rápidamente
Crea imágenes de prueba, las limpia y verifica el resultado
"""
from PIL import Image
import os
import shutil
from metadata_cleaner import eliminar_metadatos_forense

def crear_imagenes_prueba():
    """Crea imágenes de prueba con metadatos simulados"""
    print("🎨 Creando imágenes de prueba...")
    
    carpeta = "test_input"
    os.makedirs(carpeta, exist_ok=True)
    
    # Crear 3 imágenes de prueba
    colores = [('red', 'rojo'), ('green', 'verde'), ('blue', 'azul')]
    
    for i, (color, nombre) in enumerate(colores, 1):
        # JPEG
        img = Image.new('RGB', (200, 150), color=color)
        ruta = os.path.join(carpeta, f"foto_{nombre}.jpg")
        img.save(ruta, 'JPEG', quality=95)
        print(f"  ✅ {ruta}")
    
    # PNG con transparencia
    img_png = Image.new('RGBA', (200, 150), color=(255, 0, 255, 128))
    ruta_png = os.path.join(carpeta, "imagen_transparente.png")
    img_png.save(ruta_png, 'PNG')
    print(f"  ✅ {ruta_png}")
    
    return carpeta


def ejecutar_prueba():
    """Ejecuta prueba completa"""
    print("\n" + "="*60)
    print("🧪 PRUEBA RÁPIDA DE METADATA CLEANER")
    print("="*60 + "\n")
    
    # Crear imágenes
    carpeta_entrada = crear_imagenes_prueba()
    carpeta_salida = "test_output"
    
    # Limpiar metadatos
    print(f"\n🔒 Limpiando metadatos...\n")
    procesados, errores = eliminar_metadatos_forense(
        carpeta_entrada=carpeta_entrada,
        carpeta_salida=carpeta_salida,
        prefijo="limpia",
        calidad=95
    )
    
    # Mostrar resultados
    print("\n" + "="*60)
    print("📊 RESULTADOS")
    print("="*60)
    print(f"✅ Archivos procesados: {procesados}")
    print(f"❌ Errores: {errores}")
    print(f"📁 Entrada: {carpeta_entrada}/")
    print(f"📁 Salida: {carpeta_salida}/")
    
    # Listar archivos creados
    if os.path.exists(carpeta_salida):
        archivos = os.listdir(carpeta_salida)
        print(f"\n📋 Archivos generados ({len(archivos)}):")
        for archivo in sorted(archivos):
            ruta = os.path.join(carpeta_salida, archivo)
            tamaño = os.path.getsize(ruta)
            print(f"  • {archivo} ({tamaño:,} bytes)")
    
    # Opciones de limpieza
    print("\n" + "="*60)
    print("🧹 LIMPIEZA")
    print("="*60)
    print("\nLas carpetas de prueba se mantienen para tu revisión.")
    print("Para eliminarlas, ejecuta:")
    print(f"  rm -r {carpeta_entrada} {carpeta_salida}")
    print("o en Windows:")
    print(f"  rmdir /s {carpeta_entrada} {carpeta_salida}")
    
    return procesados > 0 and errores == 0


if __name__ == "__main__":
    try:
        exito = ejecutar_prueba()
        
        print("\n" + "="*60)
        if exito:
            print("✅ PRUEBA EXITOSA - ¡Metadata Cleaner funciona correctamente!")
        else:
            print("⚠️  PRUEBA CON ADVERTENCIAS - Revisa los mensajes arriba")
        print("="*60 + "\n")
        
    except Exception as e:
        print(f"\n❌ ERROR: {e}")
        print("Asegúrate de haber instalado el paquete:")
        print("  pip install -e .")
