## 1. Persistencia y Comandos de Configuración (Backend Rust)

- [x] 1.1 Crear `src-tauri/src/settings.rs` con la estructura `AppSettings` (`macos_mode`, `windows_mode`, `windows_side`, `windows_monitor_id`), lectura/escritura en `app_config_dir()/settings.json`, valores por defecto seguros y pruebas unitarias de serialización/deserialización verificadas con `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 1.2 Exponer los comandos Tauri `get_app_settings`, `update_app_settings`, `get_platform_info`, `list_monitors` y `open_settings_window`, registrándolos en `src-tauri/src/lib.rs` y verificando compilación limpia con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 2. Modo Mini Reproductor para macOS (Detección de Altura del Dock)

- [x] 2.1 Implementar en `src-tauri/src/window_manager.rs` la detección de la altura del Dock de macOS (área visible vs total y/o `defaults read com.apple.dock tilesize` con margen y clamp seguro de 44–86 px lógicos) y el comando/función para redimensionar dinámicamente la ventana `main` entre modo `normal` y modo `mini`, verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 2.2 Aplicar automáticamente el modo guardado en `settings.json` al iniciar la app en macOS (`src-tauri/src/lib.rs`) y emitir el evento `settings-changed` con `dockHeight` hacia el frontend, verificando que al alternar entre Normal y Mini la altura de ventana cambie en tiempo real.

## 3. Modo Reproductor Embebido en Barra de Tareas para Windows

- [x] 3.1 Implementar en `src-tauri/src/window_manager.rs` la enumeración de monitores conectados (`list_monitors`) con identificador estable y nombre legible, y el cálculo de geometría de la barra de tareas del monitor seleccionado (`rc_monitor` vs `rc_work` + `TrayNotifyWnd` en monitor principal, con fallback al monitor primario si se desconecta), verificando compilación condicional con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 3.2 Implementar en `src-tauri/src/window_manager.rs` el anclaje embebido en barra de tareas (lado `left` o `right`, altura exacta de la taskbar, `HWND_TOPMOST` + `SWP_NOACTIVATE` + `WS_EX_TOOLWINDOW`) y un mantenedor liviano de z-order activo únicamente en modo `embedded`, junto con la restauración limpia al modo `floating`, verificando que compile sin errores bajo `cfg(target_os = "windows")`.

## 4. Menú de Tray y Ventana de Configuración (Backend + Frontend)

- [x] 4.1 Agregar la opción `"Configuración"` en el menú del icono de la barra de menús (macOS) y del System Tray (Windows) en `src-tauri/src/lib.rs` (y en el menú contextual del widget), abriendo o enfocando una ventana secundaria `settings` creada bajo demanda con `WebviewWindowBuilder` en `index.html?view=settings`, verificando la apertura/enfoque de la ventana en ejecución local.
- [x] 4.2 Crear los tipos en `src/types/settings.ts` y el componente `src/components/SettingsWindow.tsx` (más estilos `src/styles/settings.css`) que muestre: en macOS únicamente el selector Normal / Mini; en Windows el selector Flotante / Embebido, lado (Izquierda / Derecha) y selector de monitor; y en ambos SO el texto exacto `"Creado con amor por Patrick J. Hernandez"` en la esquina inferior derecha, verificando con `npm run build`.
- [x] 4.3 Actualizar `src/App.tsx` para detectar `?view=settings` (o el label de ventana `settings`) y renderizar `SettingsWindow` sin montar el reproductor principal en esa ventana, verificando que ambas ventanas operen independientemente y sincronicen cambios mediante `settings-changed`.

## 5. Layout Compacto en Frontend (macOS Mini y Windows Embebido)

- [x] 5.1 Adaptar `src/components/AudioWidget.tsx`, `src/components/ArtworkSection.tsx`, `src/components/AudioWaveSpectrum.tsx` y `src/styles/widget.css` para soportar modo compacto (`isCompact`): ocultar `ProgressBar`, ajustar proporcionalmente la altura y la carátula animada a `--widget-height` (altura del Dock en macOS o de la barra de tareas en Windows), conservar título/artista y botones Anterior/Play-Pause/Siguiente, y deshabilitar el arrastre libre cuando Windows esté en modo embebido, verificando con `npm run build`.

## 6. Calibración Dinámica del Visualizador de Audio (Anti-Saturación + Multi-Banda)

- [x] 6.1 Implementar en `src-tauri/src/audio_visualizer.rs` (tanto en macOS CoreAudio como en Windows WASAPI Loopback) el control automático de ganancia (AGC con `rolling_avg` / `rolling_peak` y piso anti-ruido), detección de transitorios por banda y decaimiento (*release*) ágil (`~0.38`), agregando pruebas unitarias del normalizador dinámico verificadas con `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 6.2 Actualizar `src/components/AudioWaveSpectrum.tsx` para aplicar curva de potencia (`gamma ~1.5`), suavizado con caída rápida y mapeo multi-banda (`bass` en capa exterior, `bass + mid` en capa intermedia, `mid + treble` en capa interior) de modo que las alas suban y bajen con el ritmo sin quedarse bloqueadas arriba, verificando con `npm run build`.

## 7. Verificación Integral (Sin Generar Instaladores)

- [x] 7.1 Ejecutar `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` y `cargo test --manifest-path src-tauri/Cargo.toml` y confirmar cero errores de compilación y pruebas en verde tras la calibración del visualizador.
- [ ] 7.2 Verificar manualmente en macOS (`npm run tauri dev`) la opción `"Configuración"` en la barra de menús, el cambio entre Reproductor Normal y Mini Reproductor (altura igual al Dock, sin barra de progreso), los créditos en la esquina inferior derecha, la persistencia tras reiniciar y que las alas del espectro suban y bajen dinámicamente al ritmo de canciones con bajos continuos sin quedarse pegadas arriba (sin generar `.dmg` ni `.exe`).
