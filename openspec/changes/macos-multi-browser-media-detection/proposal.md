## Why

En macOS, Banana Music Controller actualmente no detecta el audio reproducido en Google Chrome ni en otros navegadores populares (Brave, Arc, Firefox, Opera, Vivaldi, Zen Browser). Esto ocurre por cuatro causas combinadas en el controlador multimedia de macOS: (1) el fallback de Safari siempre reporta `Playing` aunque la pestaña activa no tenga audio y bloquea a Chrome/Edge en la jerarquía de prioridad, (2) Chrome y Edge dependen de una lista cerrada de solo 8 dominios web, (3) los navegadores Chromium deshabilitan por defecto *"Allow JavaScript from Apple Events"* provocando fallos silenciosos al leer estado o controlar reproducción, y (4) navegadores como Brave, Arc, Firefox, Opera o Vivaldi ni siquiera son consultados.

## What Changes

- **Detección nativa de salida de audio por proceso en macOS (CoreAudio Process List):** Consultar los procesos que están emitiendo audio activamente (`kAudioHardwarePropertyProcessObjectList` + `kAudioProcessPropertyIsRunningOutput` + `kAudioProcessPropertyBundleID` en macOS 14.2+, con fallback seguro en macOS 12–14.1) para identificar con precisión qué navegador está reproduciendo audio real en ese instante.
- **Eliminación del bloqueo por Safari inactivo:** Safari ya no reportará `Playing` por defecto cuando solo tiene una página estática abierta; únicamente competirá como fuente activa si realmente está emitiendo audio o reproduciendo un elemento multimedia.
- **Soporte unificado para los navegadores más populares en macOS:**
  - **Familia Chromium (adaptador AppleScript unificado):** Google Chrome (y Canary), Brave Browser, Arc, Microsoft Edge, Opera / Opera GX, Vivaldi y Chromium.
  - **Safari:** Detección mejorada respetando el estado real de audio.
  - **Familia Gecko (Firefox / Zen Browser):** Detección mediante CoreAudio + lectura del título de ventana activa (`CGWindowListCopyWindowInfo` / System Events) sin requerir diccionario AppleScript de pestañas.
- **Detección universal de sitios web (sin lista blanca restrictiva):** Cuando un navegador está emitiendo audio real, se priorizan pestañas con multimedia en reproducción (vía JS si está permitido o mediante heurísticas ampliadas de dominios/pestañas) y se usa la pestaña activa del navegador como fallback para que funcione en cualquier plataforma web (YouTube, YouTube Music, Spotify Web, Apple Music Web, Netflix, Twitch, Kick, SoundCloud, Deezer, Tidal, Disney+, Prime Video, Udemy, Platzi, radios web, podcasts, etc.).
- **Control de reproducción confiable en todos los navegadores y corrección de enrutamiento:**
  - Corregir el enrutamiento de `AppleMusic` y `Safari` en `send_play_pause_macos`, `send_next_macos`, `send_previous_macos` y `send_seek_macos`.
  - Implementar fallback nativo mediante eventos de teclas multimedia del sistema (`NX_KEYTYPE_PLAY`, `NX_KEYTYPE_NEXT`, `NX_KEYTYPE_PREVIOUS`) cuando la ejecución de JavaScript por Apple Events esté deshabilitada o el navegador sea Firefox/Zen.
- **Identidad visual de navegadores en el widget:** Mantener compatibilidad total con `MediaSourceApp`, incorporar soporte de marca/color y fallback limpio para navegadores adicionales (Brave, Arc, Edge, Firefox, Opera, Vivaldi) conservando el contrato IPC camelCase.

## Capabilities

### New Capabilities

_(Ninguna — se amplía una capacidad existente)._

### Modified Capabilities

- `cross-platform-support`: Ampliar el requisito `Global media detection and playback control on macOS and Windows` para cubrir detección real basada en salida de audio y soporte completo de reproducción y control en los navegadores más populares de macOS (Google Chrome, Safari, Microsoft Edge, Brave, Arc, Firefox, Opera, Vivaldi y Zen Browser) sin falsos positivos ni bloqueo por pestañas inactivas.

## Impact

- **Impacto en macOS:**
  - Backend Rust: `src-tauri/src/media_controller_macos.rs` (nuevo módulo/helpers de CoreAudio Process Audio + adaptador genérico multi-navegador + fallback de teclas multimedia HID/NSEvent + corrección de enrutamiento para `AppleMusic` y `Safari`) y `src-tauri/src/media_controller.rs` (ampliación opcional de variantes de `MediaSourceApp` si se agregan navegadores específicos).
  - Frontend React/TS: `src/types/media.ts`, `src/components/ArtworkSection.tsx` y `src/utils/colorExtractor.ts` (soporte de iconos/paletas fallback para los nuevos navegadores).
  - Dependencias: Uso de frameworks nativos del sistema macOS (`CoreAudio`, `CoreFoundation`, `CoreGraphics` / `AppKit`) ya disponibles en macOS sin añadir binarios externos ni permisos invasivos adicionales.
- **Impacto en Windows:**
  - **Sin cambios funcionales ni regresiones.** Toda la lógica nueva queda aislada bajo `#[cfg(target_os = "macos")]`. En Windows se conserva intacto el flujo WinRT GSMTC multi-sesión, WASAPI Loopback y el contrato IPC compartido.
