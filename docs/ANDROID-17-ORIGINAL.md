# Android 17 original: descarga y modificaciones

## Compromiso

Sí: la base será el **código fuente original de Android 17 (AOSP)**, descargado de Google, y modificado por nosotros. No será una imagen de emulador con Play Store renombrada ni una bifurcación de RustEmuDroid/WSA.

- Rama/etiqueta objetivo al 2026-12-17: `android17-qpr2-release` / `android-17.0.0_r2` (Android 17 QPR2, SDK 37.2).
- Descarga con `repo init -u https://android.googlesource.com/platform/manifest -b android17-qpr2-release --partial-clone` y `repo sync`.
- Requisito oficial de compilación completa: unos 400 GB libres y 64 GB de RAM. La máquina actual de Muse tiene unos 144 GB libres y 7,8 GB de RAM, así que el árbol completo y la primera compilación necesitan una máquina de compilación mayor o nube adecuada. No se fingirá que ya está descargado/compilado aquí.

## Qué modificaremos en Android 17

1. **Device tree propio x86_64** para VM Windows: kernel, init, fstab, SELinux, particiones e imágenes firmadas por nosotros.
2. **HALs virtio**: gráficos gfxstream, audio, red, disco, entrada, sensores, cámara/micrófono con permisos.
3. **Launcher gaming propio**: biblioteca, perfiles por juego, rendimiento y ajustes en español.
4. **Servicio de controles**: teclado/ratón/mando → toques/joystick/cámara, perfiles automáticos por paquete, sin macros.
5. **Traductor ARM64 abierto**: Digitalis/Berberis portado a Android 17 para juegos ARM64 en PC Intel/AMD.
6. **Edición limpia**: microG, F-Droid y Aurora Store. Play Store/GMS no viene en AOSP y no se redistribuirá sin licencia; solo ruta legal del usuario o licencia futura.
7. **Actualizaciones firmadas**, recuperación, diagnóstico y matriz de compatibilidad Windows 10 22H2/Windows 11.

## Orden real

1. Diagnóstico Windows 10+ y especificaciones del PC del dueño.
2. Supervisor WHPX + crosvm/QEMU comparado.
3. Árbol AOSP Android 17 en máquina de compilación adecuada y primer arranque x86_64.
4. Gráficos/audio/entrada y perfil Free Fire.
5. ARM64, tienda limpia y prueba de juego real con cuenta secundaria.
