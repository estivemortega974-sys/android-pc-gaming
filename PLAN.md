# Android 17 gaming como aplicación de Windows — plan v2

Fecha: 2026-12-17
Estado: dirección corregida por el dueño y **ruta limpia elegida el 2026-12-17**: construir nuestra base aunque tarde más, sin bifurcar RustEmuDroid ni copiar código AGPL/propietario. Será una aplicación normal de Windows que ejecuta Android 17 dentro de Windows y traduce los recursos del PC para Android. **Compatibilidad obligatoria: Windows 10 en adelante** (objetivo soportado Windows 10 22H2 x64 y Windows 11 x64; builds anteriores de Windows 10 solo experimentales si WHPX/controladores lo permiten). Falta elegir nombre, confirmar especificaciones del PC y probar Free Fire en hardware real.

## Visión exacta

Instalar un `.exe`, abrirlo como cualquier programa y entrar a un Android 17 completo en una ventana o pantalla completa, con Play Store, juegos, teclado, ratón y mando. Al abrir Free Fire, los controles del PC se adaptan automáticamente al juego: WASD mueve, el ratón mira/apunta, clic izquierdo dispara y cada tecla pulsa el botón táctil correspondiente, sin macros ni disparo automático.

No es Android convertido en programas nativos de Windows. Por dentro habrá una máquina virtual ligera x86_64 acelerada por Windows Hypervisor Platform (WHPX/Hyper-V). Android verá dispositivos virtuales, pero el trabajo real lo harán el procesador, la RAM, la GPU, el disco, la red, el audio y los periféricos del PC.

## Traducción de recursos

| Recurso de Windows | Cómo lo recibe Android |
|---|---|
| CPU Intel/AMD | Virtualización WHPX/Hyper-V; Android x86_64 corre casi nativo, sin emular todo el procesador. |
| Juegos ARM64 | Traducción binaria ARM64 → x86_64 con libndk_translation/Berberis en la ruta Google, o Digitalis abierto en la ruta propia. |
| GPU | gfxstream reenvía OpenGL ES/Vulkan de Android al controlador gráfico real de Windows; ANGLE puede convertir OpenGL ES a Vulkan/Direct3D según el juego. No es paso directo PCI de la GPU. |
| RAM/disco | Perfil configurable, disco virtual disperso, instantáneas y respaldo. |
| Pantalla | Ventana redimensionable, pantalla completa, 60/90/120/144 Hz según monitor y juego. |
| Teclado/ratón/mando | Mapeador propio: teclas a toques, WASD a joystick virtual, ratón a cámara/apuntado, XInput para mando. |
| Audio/micrófono/cámara | Puentes WASAPI y webcam de Windows hacia Android, con permisos visibles. |
| Red | NAT segura por defecto; puente opcional para red local. |
| Archivos/portapapeles/notificaciones | Carpeta compartida limitada, sincronización opcional y notificaciones de Windows. |

## Lo que ya existe y debemos aprender, no fingir que inventamos

### 1. RustEmuDroid — mejor base inmediata para prototipo
- Aplicación de escritorio en Rust para Windows/Linux x86_64, AGPL-3.0.
- Descarga desde Google, tras aceptar términos, el emulador y la imagen Android 17 con Play Store; no redistribuye la imagen dentro del ZIP.
- Usa virtualización del PC, GPU del anfitrión, perfiles por juego, editor de controles WASD/ratón/mando, varias instancias y diagnóstico.
- Su documentación ya trata fallos gráficos de juegos Android 17 con ANGLE, controladores corregidos, tasas de refresco y perfiles por paquete.
- Si lo bifurcamos, nuestras modificaciones quedan bajo AGPL y debemos publicar el código fuente correspondiente. Eso encaja con un proyecto comunitario, pero no con cerrarlo después como propietario sin rehacerlo.

### 2. WSA-AOSP — prueba de que Android 17 puede vivir como subsistema de Windows
- Android 17 AOSP, kernel Linux 6.18, Play Store, gfxstream/Dozen, Vulkan 1.4, OpenGL ES 3.2 + AEP, traducción ARM64/ARM32 y `wsapad.exe` para teclado/ratón/mando.
- Pero conserva el anfitrión y la partición vendor propietarios de Microsoft WSA, su sistema de construcción no es público, son builds de prueba no oficiales, solo Windows 11 x64 y probado en un PC.
- Sirve como laboratorio y referencia técnica, no como base limpia para publicar nuestro producto.

### 3. BIFRÖST — mejor referencia para motor propio a largo plazo
- Subsistema Android abierto para Windows 11 x64 en Rust/Tauri, Apache-2.0.
- WHPX con QEMU/crosvm, LineageOS 24/Android 17 x86_64, integración con Windows, instalador, bandeja, portapapeles, notificaciones y ventanas por app.
- Todavía no resuelve igual de bien Play Store, traducción ARM propietaria ni GPU gaming: su aceleración virgl declarada es OpenGL ES 2.0 opcional y el modo por defecto usa SwiftShader para compatibilidad ES 3.1.
- Es la ruta para dejar de depender del emulador de Google cuando nuestro motor madure.

### 4. Digitalis — traductor ARM abierto para el futuro
- Backend ARM64 → x86_64 abierto sobre Berberis/AOSP, Apache-2.0, hoy construido sobre AOSP 16.
- Puede liberar la ruta propia de libndk_translation propietario, pero necesita portar/probar en Android 17 y medir juegos reales.

## Arquitectura recomendada — ruta limpia elegida

Regla de limpieza: código del anfitrión escrito por nosotros; solo componentes abiertos con licencia compatible y avisos incluidos. Nada de copiar RustEmuDroid (AGPL), el anfitrión WSA de Microsoft, Play Store/GMS, libndk_translation ni Houdini dentro de nuestro instalador. QEMU, si se usa, irá como proceso separado cumpliendo GPL; la preferencia es crosvm (BSD) + gfxstream (Apache-2.0) + Mesa/ANGLE.

### Fase 0 — Diagnóstico Windows 10+
- `.exe` propio que comprueba Windows/build/edición, CPU, virtualización, WHPX, RAM, GPU/controlador, disco y monitor.
- Informe exportable en español, sin telemetría ni datos personales.
- Matriz mínima: Windows 10 22H2 Home/Pro y Windows 11 Home/Pro, Intel/AMD, GPU Intel/AMD/NVIDIA.

### Fase 1 — Motor Android 17 propio
- Aplicación Windows propia en Rust, instalador `.exe`, interfaz en español, marca elegida por el dueño.
- Supervisor propio de VM con WHPX; crosvm como primera opción y QEMU-WHPX como comparación.
- Imagen Android 17 x86_64 construida por nosotros desde AOSP/LineageOS, con launcher gaming, servicios de controles, perfiles, diagnóstico y actualizaciones firmadas.
- Gráficos gfxstream/ANGLE/Mesa hacia la GPU real; perfiles por juego y por controlador.
- Traductor ARM64 abierto Digitalis/Berberis portado y medido en Android 17; si no alcanza, se declara el hueco en vez de meter binarios propietarios a escondidas.
- Edición limpia con microG/F-Droid/Aurora Store. Play Store solo como componente que el usuario descarga/añade por su cuenta tras aceptar términos, o con licencia futura de Google; nunca redistribuida por nosotros sin permiso.
- Mapeador visual por juego con perfiles importables/exportables y detección automática del paquete en primer plano.

### Fase 2 — Producto gaming completo
- Biblioteca, ventana/pantalla completa, capturas/grabación, audio/micrófono/cámara, archivos, portapapeles, notificaciones y mandos.
- Ventanas por app y accesos directos en Inicio/escritorio cuando el motor lo permita sin romper rendimiento.
- Publicación comunitaria solo con componentes que podamos redistribuir legalmente.

## Perfil inicial propuesto para Free Fire

- WASD: joystick de movimiento.
- Ratón: cámara/apuntado; sensibilidad X/Y separada.
- Clic izquierdo: disparar. Clic derecho: apuntar/mira.
- Shift: correr. Espacio: saltar. C: agacharse. Z: tumbarse.
- R: recargar. F: interactuar/recoger. G: granada.
- 1/2: armas. Q/E: asomarse si el HUD lo permite. Tab: mochila. M: mapa.
- Alt: liberar cursor. Esc: menú/salir de captura. Rueda: cambio de arma o zoom según prueba.
- Sin macros, sin auto-disparo, sin root y sin modificar el APK. Primera prueba con cuenta secundaria.

## Prueba de aceptación v0.1

En el PC real del dueño, sin borrar ni reparticionar Windows, y repitiendo la matriz en **Windows 10 22H2** y **Windows 11**:

1. Instalar con un `.exe` normal y desinstalar limpio.
2. Detectar virtualización/WHPX y GPU; si falta algo, decir exactamente qué activar.
3. Descargar Android 17 Play Store desde Google tras aceptar términos y verificar hashes.
4. Arrancar en ventana y pantalla completa con audio, red, teclado, ratón y mando.
5. Iniciar sesión en Play Store e instalar Free Fire oficial con cuenta secundaria.
6. Entrar a entrenamiento/partida de prueba, aplicar el perfil de controles y jugar una partida completa.
7. Medir tiempo de arranque, FPS medio/mínimo, frame pacing, latencia de entrada, CPU/RAM/GPU, temperatura y cierres.
8. Cerrar y reabrir conservando cuenta, juego, controles y datos.
9. Repetir con al menos tres juegos más de Play Store y registrar compatibilidad honesta.

Objetivo inicial, no promesa: 1080p y 60 FPS estables en Free Fire si el PC lo permite. La cifra real manda después de medir.

## Límites que no se esconden

- Play Store/GMS y libndk_translation no son piezas libres para empaquetar y redistribuir como nuestras. La descarga directa por el usuario y la aceptación de términos reducen el problema, pero el uso comercial/comunitario debe revisarse antes de publicar.
- Android dentro de Windows seguirá siendo detectable como entorno virtual/emulador por algunos juegos. Play Integrity o Garena pueden bloquear inicio de sesión, emparejar aparte o sancionar si consideran ventaja el mapeo. No se prometerá “anti-ban” ni se ocultará el entorno con trucos.
- Android 17 x86_64 es 64-bit: apps solo ARM32/x86 de 32 bits necesitan perfil antiguo o traducción adicional; no todo el catálogo funcionará.
- La GPU se comparte por traducción de API, no se entrega entera por PCI. Algunos controladores Intel/AMD/NVIDIA fallarán con Vulkan/OpenGL ES concretos y necesitarán perfiles.
- Hace falta virtualización activada en BIOS/UEFI y WHPX/Virtual Machine Platform. En algunos PC habrá conflicto con otros emuladores, hipervisores o anti-trampas de Windows.
- Compilar y mantener Android 17 completo exige una máquina de construcción mucho mayor que la actual de Muse. La v0.1 evita eso usando imagen oficial; la imagen propia llegará por fases.

## Datos que faltan

- Windows 10 22H2 o Windows 11, edición y compilación; builds anteriores de Windows 10 se tratarán como experimentales.
- CPU, RAM, GPU, disco libre, monitor/Hz y mando.
- Si la virtualización ya está activada.
- Nombre del producto y si llevará la marca Turrón o una marca separada.

## Fuentes revisadas el 2026-12-17

- RustEmuDroid: https://github.com/felipemarques/RustEmuDroid
- WSA-AOSP: https://github.com/Ognisty321/WSA-AOSP
- BIFRÖST: https://github.com/kiramman-mp3/bifrost
- Digitalis: https://github.com/DigitalisX64/digitalis
- Aceleración Android Emulator: https://developer.android.com/studio/run/emulator-acceleration.html
- crosvm WHPX/gfxstream: https://github.com/google/crosvm
