# Proposal

## Why

En las pruebas realizadas en Windows 11 se detectaron tres fallos críticos que impiden usar el reproductor con la misma calidad que en macOS: la animación de audio se queda inactiva, el modo mini reproductor embebido no se ubica dentro de la barra de tareas (especialmente cuando la barra está en la parte superior y/o en tamaño pequeño), y los botones de control multimedia (Play/Pause, Siguiente, Anterior) no responden de forma confiable. Resolver estos tres puntos ahora garantiza paridad real en Windows 11 antes de generar los instaladores finales.

## What Changes

- **Visualizador de audio WASAPI en Windows (`src-tauri/src/audio_visualizer.rs`)**:
  - Eliminar el bloqueo del ciclo de emisión cuando WASAPI entrega `packet_size == 0` o cuando ocurre una reconexión/error de endpoint, manteniendo emisión estable a ~35 Hz con fallback animado suave mientras el estado de reproducción sea `Playing` y decaimiento a cero al pausar.
  - Validar el subformato real de `WAVEFORMATEXTENSIBLE` (IEEE Float 32-bit vs PCM 16/32-bit), ajustar el `noise_floor` para volumen bajo en Windows y contemplar respaldo de endpoint (`eMultimedia` si `eConsole` no entrega paquetes).
- **Mini reproductor embebido adaptable en barra de tareas de Windows (`src-tauri/src/window_manager.rs`, `src/components/AudioWidget.tsx`, `src/styles/widget.css`)**:
  - Detectar dinámicamente la ubicación real de la barra de tareas en cualquiera de sus bordes (superior, inferior, lateral) comparando `rc_monitor` vs `rc_work` y consultando `Shell_TrayWnd` / `Shell_SecondaryTrayWnd`, eliminando la suposición de que siempre está abajo.
  - Posicionar el widget **dentro** de la altura real de la barra de tareas (incluyendo el tamaño **Pequeño** de Windows 11, ~32–40 px lógicos), alineado junto a `TrayNotifyWnd` sin invadir la ventana activa adyacente.
  - Adaptar las proporciones del layout embebido (carátula, botones, tipografía, padding y fondo sutil integrado) cuando la barra es pequeña (`<= 42 px`) y reforzar el z-order de manera reactiva para evitar que la barra tape el reproductor al hacer clic en ella.
- **Controles de reproducción directos vía WinRT GSMTC (`src-tauri/src/media_controller.rs`)**:
  - Reemplazar el envío directo de `keybd_event` en `media_play_pause`, `media_next` y `media_previous` por invocaciones nativas sobre la sesión seleccionada por `select_best_windows_session` (`TryTogglePlayPauseAsync`, `TrySkipNextAsync`, `TrySkipPreviousAsync`).
  - Alinear `perform_gsmtc_seek` para usar `select_best_windows_session` en lugar de `GetCurrentSession()`.
  - Conservar `SendInput` (con `KEYEVENTF_EXTENDEDKEY`) únicamente como fallback cuando GSMTC no acepte el comando o no exista sesión activa.

## Capabilities

### New Capabilities
- `windows-taskbar-adaptive-embedding`: Posicionamiento, dimensionado ultra-compacto y gestión de z-order del mini reproductor dentro de la barra de tareas de Windows 11/10 en cualquier borde (superior o inferior), monitor y tamaño de barra (pequeño, estándar o grande).
- `windows-gsmtc-playback-controls`: Despacho confiable de acciones multimedia (`Play/Pause`, `Next`, `Previous`, `Seek`) directamente contra la sesión GSMTC prioritaria en Windows, con respaldo seguro mediante `SendInput`.

### Modified Capabilities
- `tray-only-and-audio-visualizer`: Garantizar en Windows la emisión continua a ~35 Hz de `audio-bands-update` con validación de formato WASAPI, sensibilidad adecuada en volúmenes bajos y fallback animado suave cuando haya reproducción activa sin señal loopback.

## Impact

- **Windows (10/11 x64)**:
  - **Backend Rust**: `src-tauri/src/audio_visualizer.rs`, `src-tauri/src/window_manager.rs`, `src-tauri/src/media_controller.rs` y `src-tauri/Cargo.toml` (features Win32 si se requiere `SendInput` / `Win32_UI_Input_KeyboardAndMouse`).
  - **Frontend React/CSS**: `src/components/AudioWidget.tsx`, `src/components/PlaybackControls.tsx` (si requiere props de tamaño compacto) y `src/styles/widget.css` (reglas condicionales bajo `.is-embedded` / barras pequeñas `<= 42 px`).
- **macOS (12+ Apple Silicon / Intel)**:
  - **Sin cambios funcionales ni regresiones**: Todos los ajustes de backend viven estrictamente bajo `#[cfg(target_os = "windows")]`. Los estilos ultra-compactos del frontend se acotan a la clase `.is-embedded` (exclusiva de Windows) para no alterar el modo normal ni el modo mini del Dock en macOS.
