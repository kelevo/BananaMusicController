## 1. Modelo de fuentes multimedia y detección nativa de audio por proceso (macOS)

- [x] 1.1 Ampliar `MediaSourceApp` en `src-tauri/src/media_controller.rs` y `src/types/media.ts` con variantes para navegadores populares (`Brave`, `Arc`, `Edge`, `Firefox`, `Opera`, `Vivaldi`) preservando compatibilidad con los valores existentes; verificar que `npm run build` y `cargo check --manifest-path src-tauri/Cargo.toml` compilan sin errores ni advertencias.
- [x] 1.2 Implementar en `src-tauri/src/media_controller_macos.rs` el helper FFI de CoreAudio (`kAudioHardwarePropertyProcessObjectList`, `kAudioProcessPropertyIsRunningOutput`, `kAudioProcessPropertyBundleID`, `kAudioProcessPropertyPID`) que retorna los procesos y `bundle_id` con salida de audio activa en macOS 14.2+ (degradando limpiamente a conjunto vacío en macOS 12–14.1), e incluir prueba unitaria de clasificación de bundle IDs; verificar con `cargo test --manifest-path src-tauri/Cargo.toml`.

## 2. Registro unificado de navegadores y detección sin falsos positivos

- [x] 2.1 Definir el registro declarativo `BROWSER_REGISTRY` en `src-tauri/src/media_controller_macos.rs` cubriendo Google Chrome (+ Canary), Safari, Brave Browser, Arc, Microsoft Edge, Opera (+ Opera GX), Vivaldi, Firefox, Zen Browser y Chromium, y reemplazar `is_app_running` por detección segura sin truncamiento de 15 caracteres; verificar con pruebas unitarias de resolución de navegadores y `cargo test`.
- [x] 2.2 Reemplazar las funciones duplicadas `fetch_from_chrome` y `fetch_from_edge` por un adaptador genérico Chromium y actualizar `fetch_from_safari` para eliminar el fallback ciego de pestaña activa cuando Safari no emite audio: priorizar navegadores con salida de audio real confirmada por CoreAudio, soportar cualquier sitio web (sin lista blanca restrictiva de 8 dominios) y mantener estado `Paused` solo cuando JS lo confirme o como retención breve tras pausar; verificar que Safari inactivo ya no bloquea a Chrome en pruebas unitarias de selección de candidatos.
- [x] 2.3 Implementar soporte para navegadores Gecko (Firefox y Zen Browser) leyendo el título de ventana principal por PID (`CGWindowListCopyWindowInfo` / fallback seguro) cuando CoreAudio confirma salida de audio activa y limpiando sufijos del navegador (`— Mozilla Firefox`, `- Zen Browser`); verificar con pruebas unitarias de limpieza de títulos y `cargo test`.

## 3. Controles de reproducción y fallback nativo de teclas multimedia

- [x] 3.1 Corregir el enrutamiento en `send_play_pause_macos`, `send_next_macos`, `send_previous_macos` y `send_seek_macos` para manejar correctamente `MediaSourceApp::AppleMusic`, `MediaSourceApp::Safari` y todos los navegadores registrados en `BROWSER_REGISTRY`; verificar con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 3.2 Implementar el fallback nativo de teclas multimedia macOS (`NX_KEYTYPE_PLAY`, `NX_KEYTYPE_NEXT`, `NX_KEYTYPE_PREVIOUS` vía evento del sistema macOS) cuando el control JS por Apple Events falle o no esté disponible (por ejemplo, Chrome/Brave/Arc/Edge con JS desactivado o Firefox/Zen); verificar compilación limpia con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 4. Identidad visual en frontend y verificación integral

- [x] 4.1 Añadir iconos SVG fallback limpios en `src/components/ArtworkSection.tsx` y paletas de 4 colores en `src/utils/colorExtractor.ts` para `Brave`, `Arc`, `Edge`, `Firefox`, `Opera` y `Vivaldi` manteniendo las carátulas HD de YouTube/Spotify/SoundCloud cuando existan; verificar con `npm run build`.
- [x] 4.2 Ejecutar validación integral: `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml`, `cargo test --manifest-path src-tauri/Cargo.toml` (0 warnings y 100% de pruebas pasando) y validar la detección en vivo reproduciendo audio en Google Chrome mientras Safari está abierto e inactivo.
