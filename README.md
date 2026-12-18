# Android PC Gaming — base limpia

Proyecto para ejecutar **Android 17 como aplicación normal de Windows**, desde **Windows 10 en adelante**, usando los recursos reales del PC: CPU, RAM, GPU, disco, red, audio, teclado, ratón y mando.

## Decisión del dueño

Ruta limpia: construir nuestra base aunque tarde más. No bifurcamos RustEmuDroid ni copiamos código AGPL o propietario. Solo usaremos componentes abiertos con licencia compatible, con sus avisos, y código del anfitrión escrito por nosotros.

## Estado real

**v0.0.2 — Diagnóstico Windows 10+ con perfil Esencial** (`dist/Android-PC-Gaming-v0.0.2.exe`). Todavía no incluye Android. Comprueba Windows/build/edición, CPU, virtualización, WHPX, RAM, GPU/controlador y disco; un PC de 4 GB ya no queda bloqueado, entra en perfil Esencial 720p/30 FPS. Exporta un informe en español sin telemetría.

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
- Diagnóstico v0.0.2: https://github.com/estivemortega974-sys/android-pc-gaming/releases/download/v0.0.2/Android-PC-Gaming-v0.0.2.exe
- Página escondida del laboratorio: https://modelchat.onrender.com/laboratorio/android-pc-gaming
- SHA-256 del `.exe`: `d8fadc0899cc7f268716c52dcb5e5a0fe732286ddcbb1065940b21cb445d99b4`
