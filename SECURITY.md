# Seguridad

## Versiones soportadas

Lorkhan Codet está en fase beta. Solo la última versión publicada en la rama principal recibe correcciones de seguridad.

| Versión | Soporte |
| --- | --- |
| 0.1.0-beta.x | Sí |
| Anteriores | No |

## Cómo reportar una vulnerabilidad

No abras un issue público para vulnerabilidades. Usá el formulario de **Security Advisories** del repositorio en GitHub:

<https://github.com/thiagojvarg/lorkhan-codet/security/advisories/new>

Incluí, si es posible:

- Versión de Lorkhan Codet y sistema operativo.
- Descripción del problema y su impacto.
- Pasos para reproducirlo o una prueba de concepto mínima.
- Cualquier mitigación sugerida.

El mantenedor intentará confirmar el reporte y coordinar una corrección y divulgación responsable.

## Superficie de riesgo relevante

Lorkhan Codet abre archivos y carpetas locales, ejecuta comandos configurados por el usuario y lanza servidores LSP externos. Revisá los comandos de ejecución y LSP antes de usarlos con proyectos no confiables, y evitá ejecutar la aplicación con privilegios elevados.
