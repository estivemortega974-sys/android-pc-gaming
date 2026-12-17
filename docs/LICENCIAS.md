# Política de licencias — ruta limpia

## Permitido con avisos

- Código nuestro.
- Componentes Apache-2.0, MIT, BSD y similares, conservando copyright y licencia.
- AOSP/LineageOS según la licencia de cada módulo.
- crosvm (BSD), gfxstream (Apache-2.0), ANGLE (BSD), Mesa (MIT) y Digitalis (Apache-2.0), verificando cada versión integrada.
- QEMU solo como proceso separado y cumpliendo GPL, incluida la oferta/código fuente que corresponda; preferencia por crosvm para simplificar.

## No copiar ni redistribuir sin permiso

- RustEmuDroid: AGPL-3.0. Se estudió su documentación pública; no se copia su código en esta base.
- Anfitrión, vendor e initrd propietarios de Microsoft WSA.
- Google Play Store, Google Play services/GMS y libndk_translation.
- Intel Houdini.
- APKs o datos de juegos.

## Play Store

La edición limpia llevará microG/F-Droid/Aurora Store. Play Store solo podrá añadirse por el propio usuario tras aceptar los términos de Google, o preinstalarse si en el futuro existe licencia/certificación. Nunca se presentará una descarga propietaria como si fuera parte libre de nuestro producto.

## Registro obligatorio

Cada componente integrado debe anotar nombre, versión, origen, licencia, cambios y avisos antes de entrar en una versión pública.
