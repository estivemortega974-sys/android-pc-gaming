# Arquitectura limpia

## Principio

El anfitrión de Windows es código nuestro. Los componentes de terceros deben ser abiertos, con licencia compatible y avisos incluidos. La investigación de otros proyectos sirve para entender problemas y límites, no para copiar su código.

## Capas

```text
Aplicación Windows propia (Rust)
  ├─ Diagnóstico Windows 10+ / WHPX / GPU
  ├─ Biblioteca y perfiles de juegos
  ├─ Mapeador teclado/ratón/mando
  ├─ Supervisor de VM e IPC local
  └─ Actualizaciones firmadas y recuperación
          │
          ▼
Motor VM abierto (crosvm preferido; QEMU-WHPX comparado)
  ├─ WHPX: CPU casi nativa
  ├─ virtio: disco, red, audio, entrada, sensores
  └─ gfxstream/ANGLE/Mesa: GPU real de Windows
          │
          ▼
Android 17 x86_64 construido por nosotros
  ├─ AOSP/LineageOS + launcher gaming
  ├─ Servicios de controles y perfiles
  ├─ Digitalis/Berberis: ARM64 → x86_64
  └─ microG/F-Droid/Aurora Store en edición limpia
```

## Windows 10 en adelante

- Objetivo soportado: Windows 10 22H2 x64 y Windows 11 x64.
- WHPX existe desde Windows 10 1803, pero QEMU lo prueba desde Windows 10 2004; por seguridad, controladores y mantenimiento, 22H2 es el suelo soportado.
- No depender de APIs exclusivas de Windows 11 ni del anfitrión WSA.
- WebView2 no será requisito del núcleo; la interfaz debe funcionar en Windows 10 sin descargas frágiles.
- Cada función nueva se prueba en Windows 10 22H2 y Windows 11 antes de llamarse compatible.

## Traducción de recursos

| Windows | Android |
|---|---|
| CPU | WHPX, ejecución x86_64 casi nativa |
| Código ARM64 | Digitalis/Berberis |
| GPU | gfxstream/ANGLE/Mesa sobre el controlador real |
| RAM/disco | Perfil configurable y disco virtual disperso |
| Teclado/ratón/mando | Mapeador propio a toques/joystick/cámara |
| Audio/micrófono/cámara | Puentes con permisos visibles |
| Red/archivos | NAT por defecto y carpeta compartida limitada |
