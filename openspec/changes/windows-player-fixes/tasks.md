# Tasks

## 1. Visualizador de Audio WASAPI en Windows (`src-tauri/src/audio_visualizer.rs`)

- [x] 1.1 Refactorizar `run_wasapi_loopback_loop` para no interrumpir el ciclo de emisión cuando `packet_size == 0`, mantener la emisión a ~35 Hz con fallback animado cuando `is_playing == true` (y decaimiento a cero al pausar), y emitir fallback durante reconexiones/errores probando `eConsole` con respaldo `eMultimedia`, verificando con `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 1.2 Implementar decodificación segura de `WAVEFORMATEXTENSIBLE` (distinguiendo IEEE Float 32-bit, PCM entero 32-bit y PCM 16-bit con sanitización de muestras no finitas) y ajustar el `noise_floor` de Windows para volúmenes bajos, agregando pruebas unitarias del decodificador/normalizador verificadas con `cargo test --manifest-path src-tauri/Cargo.toml`.

## 2. Controles Multimedia Directos vía GSMTC en Windows (`src-tauri/src/media_controller.rs`)

- [x] 2.1 Reemplazar el despacho directo de `keybd_event` en `media_play_pause`, `media_next` y `media_previous` por un helper WinRT en hilo MTA dedicado que invoque `TryTogglePlayPauseAsync`, `TrySkipNextAsync` y `TrySkipPreviousAsync` sobre `select_best_windows_session(&mgr)`, y actualizar `perform_gsmtc_seek` para usar la misma selección prioritaria, verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 2.2 Implementar fallback seguro mediante tecla multimedia extendida (`KEYEVENTF_EXTENDEDKEY`) únicamente cuando no haya sesión GSMTC o el comando nativo devuelva `false`/error, verificando compilación limpia en Windows con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 3. Mini Reproductor Embebido Adaptable en Barra de Tareas (`src-tauri/src/window_manager.rs` y Frontend)

- [x] 3.1 Actualizar `apply_windows_embedded_layout` en `src-tauri/src/window_manager.rs` para detectar dinámicamente el borde real de la barra de tareas (superior o inferior vía `rc_monitor` vs `rc_work`, con respaldo `GetWindowRect` en `Shell_TrayWnd` / `Shell_SecondaryTrayWnd`), soportar alturas de barra pequeña (`26..=96` px físicos escalados) con inset vertical limpio, y validar `TrayNotifyWnd` para alinear a la izquierda del área de notificaciones sin solapar iconos, verificando con pruebas unitarias de cálculo de geometría mediante `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 3.2 Mejorar `start_windows_embedded_zorder_keeper` para vigilar con mayor reactividad (`~350ms`) si la barra de tareas toma el foco (`GetForegroundWindow`) y reafirmar `HWND_TOPMOST | SWP_NOACTIVATE` (así como re-alinear si cambió la geometría de la barra), verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 3.3 Adaptar el layout embebido ultra-compacto en `src/components/AudioWidget.tsx`, `src/components/PlaybackControls.tsx` y `src/styles/widget.css` (acotado a `.is-embedded` y alturas `<= 42px`) para escalar carátula, botones, tipografía, padding y fondo sutil integrado sin desbordar barras pequeñas ni alterar macOS, verificando compilación limpia con `npm run build`.

## 4. Verificación Integral en Windows 11

- [x] 4.1 Ejecutar `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` y `cargo test --manifest-path src-tauri/Cargo.toml` confirmando cero errores y todas las pruebas en verde.
- [x] 4.2 Verificar manualmente en Windows 11 (`npm run dev:all`) que: (1) las ondas de audio animen al reproducir y descansen al pausar, (2) el modo embebido encaje limpiamente dentro de la barra de tareas superior en tamaño Pequeño junto al System Tray sin taparse al hacer clic, y (3) los botones Play/Pause, Siguiente, Anterior y Seek controlen de forma confiable Spotify y navegadores.
