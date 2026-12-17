# Android PC Gaming — base limpia

Proyecto para ejecutar **Android 17 como aplicación normal de Windows**, desde **Windows 10 en adelante**, usando los recursos reales del PC: CPU, RAM, GPU, disco, red, audio, teclado, ratón y mando.

## Decisión del dueño

Ruta limpia: construir nuestra base aunque tarde más. No bifurcamos RustEmuDroid ni copiamos código AGPL o propietario. Solo usaremos componentes abiertos con licencia compatible, con sus avisos, y código del anfitrión escrito por nosotros.

## Estado real

**v0.0.1 — Diagnóstico Windows 10+ construido** (`dist/Android-PC-Gaming-v0.0.1.exe`). Todavía no incluye Android ni está probado en un Windows real. Esta primera pieza comprueba si un PC puede entrar al proyecto: Windows/build/edición, CPU, virtualización, WHPX, RAM, GPU/controlador y disco. Exporta un informe en español sin telemetría.

No se presenta como emulador terminado ni como Android funcionando. Es la primera piedra verificable.

## Compatibilidad objetivo

- Soportado: Windows 10 22H2 x64 y Windows 11 x64.
- Experimental: Windows 10 2004–21H2 x64 si WHPX y controladores lo permiten.
- No objetivo inicial: Windows 7/8, Windows 10 de 32 bits, Windows ARM.
- Matriz: Home/Pro, Intel/AMD, GPU Intel/AMD/NVIDIA.

## Arquitectura por fases

1. Diagnóstico y perfiles propios.
2. Supervisor WHPX propio con crosvm como primera opción y QEMU-WHPX como comparación.
3. Imagen Android 17 x86_64 construida desde AOSP/LineageOS.
4. Gráficos gfxstream/ANGLE/Mesa hacia la GPU real.
5. Traductor ARM64 abierto Digitalis/Berberis.
6. Biblioteca gaming, mapeador visual y perfiles por juego.
7. Edición limpia con microG/F-Droid/Aurora Store; Play Store solo añadida por el usuario tras aceptar términos o con licencia futura.

Detalle en `PLAN.md` y `docs/ARQUITECTURA.md`.

## Descarga y página del proyecto

- Repositorio público: https://github.com/estivemortega974-sys/android-pc-gaming
- Diagnóstico v0.0.1: https://github.com/estivemortega974-sys/android-pc-gaming/releases/download/v0.0.1/Android-PC-Gaming-v0.0.1.exe
- Página escondida del laboratorio: https://modelchat.onrender.com/laboratorio/android-pc-gaming
- SHA-256 del `.exe`: `7737843ac1435a5cfb396822ba96ae0112644341e33b21a6a521057ed94bf08a`
