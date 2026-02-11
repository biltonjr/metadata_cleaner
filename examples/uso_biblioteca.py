#!/usr/bin/env python3
"""
Ejemplo de uso de Metadata Cleaner como biblioteca
"""
from metadata_cleaner import eliminar_metadatos_forense
import os


def ejemplo_basico():
    """Ejemplo básico de limpieza de metadatos"""
    print("=" * 60)
    print("EJEMPLO 1: Limpieza básica")
    print("=" * 60)
    
    carpeta_entrada = "./imagenes_originales"
    carpeta_salida = "./imagenes_limpias"
    
    # Verificar que existe la carpeta de entrada
    if not os.path.exists(carpeta_entrada):
        print(f"⚠️  La carpeta '{carpeta_entrada}' no existe.")
        print("   Crea esta carpeta y coloca algunas imágenes para probar.")
        return
    
    # Ejecutar limpieza
    procesados, errores = eliminar_metadatos_forense(
        carpeta_entrada=carpeta_entrada,
        carpeta_salida=carpeta_salida
    )
    
    print(f"\n📊 Resultado: {procesados} procesados, {errores} errores")


def ejemplo_personalizado():
    """Ejemplo con parámetros personalizados"""
    print("\n" + "=" * 60)
    print("EJEMPLO 2: Limpieza con parámetros personalizados")
    print("=" * 60)
    
    carpeta_entrada = "./fotos_vacaciones"
    carpeta_salida = "./fotos_publicar"
    
    if not os.path.exists(carpeta_entrada):
        print(f"⚠️  La carpeta '{carpeta_entrada}' no existe.")
        return
    
    # Limpieza con prefijo personalizado y calidad específica
    procesados, errores = eliminar_metadatos_forense(
        carpeta_entrada=carpeta_entrada,
        carpeta_salida=carpeta_salida,
        prefijo="vacaciones",  # Prefijo personalizado
        calidad=90  # Calidad JPEG al 90%
    )
    
    print(f"\n📊 Resultado: {procesados} procesados, {errores} errores")


def ejemplo_alta_calidad():
    """Ejemplo para imágenes profesionales con máxima calidad"""
    print("\n" + "=" * 60)
    print("EJEMPLO 3: Limpieza profesional (alta calidad)")
    print("=" * 60)
    
    carpeta_entrada = "./portfolio_original"
    carpeta_salida = "./portfolio_web"
    
    if not os.path.exists(carpeta_entrada):
        print(f"⚠️  La carpeta '{carpeta_entrada}' no existe.")
        return
    
    # Alta calidad para uso profesional
    procesados, errores = eliminar_metadatos_forense(
        carpeta_entrada=carpeta_entrada,
        carpeta_salida=carpeta_salida,
        prefijo="portfolio",
        calidad=98  # Calidad muy alta
    )
    
    print(f"\n📊 Resultado: {procesados} procesados, {errores} errores")


def ejemplo_batch_multiple_carpetas():
    """Ejemplo de procesamiento de múltiples carpetas"""
    print("\n" + "=" * 60)
    print("EJEMPLO 4: Procesamiento de múltiples carpetas")
    print("=" * 60)
    
    carpetas = [
        ("./eventos/boda", "./eventos_limpios/boda", "boda", 95),
        ("./eventos/cumpleanos", "./eventos_limpios/cumpleanos", "cumple", 95),
        ("./eventos/graduacion", "./eventos_limpios/graduacion", "grad", 95),
    ]
    
    total_procesados = 0
    total_errores = 0
    
    for entrada, salida, prefijo, calidad in carpetas:
        if not os.path.exists(entrada):
            print(f"⚠️  Saltando '{entrada}' (no existe)")
            continue
        
        print(f"\n🔄 Procesando: {entrada}")
        procesados, errores = eliminar_metadatos_forense(
            carpeta_entrada=entrada,
            carpeta_salida=salida,
            prefijo=prefijo,
            calidad=calidad
        )
        
        total_procesados += procesados
        total_errores += errores
    
    print(f"\n" + "=" * 60)
    print(f"📊 TOTAL: {total_procesados} procesados, {total_errores} errores")
    print("=" * 60)


def main():
    """Ejecutar todos los ejemplos"""
    print("🔒 EJEMPLOS DE USO DE METADATA CLEANER\n")
    
    # Ejecutar ejemplos
    ejemplo_basico()
    ejemplo_personalizado()
    ejemplo_alta_calidad()
    ejemplo_batch_multiple_carpetas()
    
    print("\n" + "=" * 60)
    print("✅ Ejemplos completados")
    print("=" * 60)
    print("\n💡 Consejos:")
    print("  • Crea las carpetas de entrada mencionadas para probar")
    print("  • Ajusta la calidad según tus necesidades (85-98)")
    print("  • Siempre mantén copias de seguridad de originales")
    print("  • Usa calidad 95+ para fotografía profesional")
    print("  • Usa calidad 85-90 para web y redes sociales")


if __name__ == "__main__":
    main()
