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
- 8 GB de RAM mínimo; 16 GB recomendado para gaming.
- 20 GB libres mínimo; 40 GB recomendado.
- GPU con controlador actualizado y Vulkan/OpenGL utilizable por gfxstream/ANGLE.
- SSD recomendado.

El diagnóstico v0.0.1 comprueba estos puntos y explica bloqueos en español. Que el diagnóstico pase no garantiza un juego concreto: GPU, controlador, Play Integrity y anti-trampas se prueban por juego y por PC.
