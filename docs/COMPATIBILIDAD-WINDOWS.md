# Compatibilidad Windows

## Objetivo

Funcionar desde Windows 10 en adelante.

| Sistema | Estado |
|---|---|
| Windows 10 22H2 x64 Home/Pro | Soportado objetivo |
| Windows 11 x64 Home/Pro | Soportado objetivo |
| Windows 10 2004–21H2 x64 | Experimental |
| Windows 10 anterior a 2004 | No soportado inicialmente |
| Windows 10 32 bits | No soportado |
| Windows ARM | Fuera de la primera etapa |
| Windows 7/8/8.1 | No soportado |

## Requisitos de trabajo

- CPU x86_64 con virtualización Intel VT-x/EPT o AMD-V/SVM activada en BIOS/UEFI.
- Windows Hypervisor Platform disponible y activada.
- Perfil Esencial desde 4 GB de RAM y CPU de 2 núcleos; Equilibrado desde 8 GB/4 núcleos; Potente desde 16 GB/4 núcleos.
- 20 GB libres mínimo; 40 GB recomendado.
- GPU con controlador actualizado y Vulkan/OpenGL utilizable por gfxstream/ANGLE.
- SSD recomendado.

## PC de referencia del dueño (diagnóstico real, 2026-12-17)

- Windows 10 22H2 x64, build 19045.
- Intel Celeron N4020, 2 núcleos, virtualización activa.
- 3,8 GB de RAM utilizable: perfil **Esencial**, no bloqueo.
- Intel UHD Graphics 600, controlador 31.0.101.2140.
- 65,7 GB libres en C:.
- WHPX quedó «sin dato» sin permisos; se confirmará al instalar el motor.
- Meta inicial en este PC: Android con 1.536 MB de RAM, 2 vCPU, 1280×720, gráficos suaves y 30 FPS objetivo. No se promete 1080p/60 ni Free Fire MAX; se medirá en hardware real.

El diagnóstico v0.0.2 comprueba estos puntos y recomienda perfil en español. Que el diagnóstico pase no garantiza un juego concreto: GPU, controlador, Play Integrity y anti-trampas se prueban por juego y por PC.
