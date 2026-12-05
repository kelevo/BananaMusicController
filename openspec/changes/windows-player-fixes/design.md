# Design

## Context

Banana Music Controller ya cuenta con soporte multiplataforma (macOS y Windows) y un modo de reproductor compacto/embebido (`compact-player-and-settings`). Sin embargo, las pruebas reales en Windows 11 —específicamente con la barra de tareas nativa en la **parte superior** y en **tamaño Pequeño**— revelaron tres fallos específicos de Windows (véase `proposal.md` para la motivación y `specs/` para los contratos de comportamiento).

## Goals / Non-Goals

**Goals:**
- Garantizar emisión continua de `audio-bands-update` (~35 Hz) en Windows con lectura segura de formatos WASAPI Loopback (`WAVEFORMATEXTENSIBLE` Float 32-bit, PCM 16-bit, PCM 32-bit) y respaldo animado cuando `is_playing == true`.
- Detectar de forma exacta la posición (superior, inferior, lateral) y altura real de la barra de tareas de Windows 11/10 (incluyendo tamaño Pequeño de ~32–40 px lógicos), posicionando el mini reproductor **dentro** de la barra junto a `TrayNotifyWnd` y adaptando el layout visual para evitar desbordamientos.
- Despachar `Play/Pause`, `Next`, `Previous` y `Seek` directamente mediante WinRT GSMTC contra la sesión elegida por `select_best_windows_session`, con fallback a `SendInput` (`KEYEVENTF_EXTENDEDKEY`).

**Non-Goals:**
- No se usa `SetParent(hwnd, Shell_TrayWnd)` ni inyección de DLLs en `explorer.exe` (en Windows 11 con barra XAML moderna provoca pérdidas de eventos de entrada en WebView2 y caídas al reiniciar Explorer).
- No se modifican las rutas de código de macOS (`media_controller_macos.rs`, `run_macos_visualizer_loop`, `get_macos_dock_height`).
- No se generan instaladores `.exe`/`.dmg` como parte del cambio hasta completar las pruebas manuales.

## Decisions

### 1. Emisión desacoplada y detección de formato WASAPI (`src-tauri/src/audio_visualizer.rs`)
- **Decisión:**
  1. **Eliminar el `continue` prematuro en `packet_size == 0`:** En cada iteración del bucle interno (~15 ms), si `packet_size > 0` se drenan todos los paquetes disponibles; si `packet_size == 0`, se continúa hacia el bloque de evaluación de `is_playing`, normalización/fallback y emisión a ~35 Hz (`emit_interval = 28ms`).
  2. **Fallback activo durante reconexión de endpoint:** Cuando `capture_result` retorna error (ej. cambio de dispositivo de audio o `AUDCLNT_E_DEVICE_INVALIDATED`), en lugar de un único `sleep(600ms)` mudo, se realiza una espera troceada (~20 iteraciones de `30ms`) emitiendo el pulso fallback si `is_playing == true` o decaimiento a cero si está en pausa.
  3. **Inspección real de `WAVEFORMATEXTENSIBLE`:** Si `wFormatTag == 0xFFFE` (`WAVE_FORMAT_EXTENSIBLE`), leer el GUID `SubFormat` (`KSDATAFORMAT_SUBTYPE_IEEE_FLOAT` vs `KSDATAFORMAT_SUBTYPE_PCM`) y `wBitsPerSample` (`16` o `32`) para decodificar `f32`, `i16` o `i32` correctamente sin producir `NaN`.
  4. **Sensibilidad en volumen bajo + fallback coherente con macOS:** Reducir `noise_floor` en Windows (`0.004` / `0.003` / `0.0025`) y, cuando `is_playing == true` pero el RMS capturado permanece debajo del umbral mínimo durante varios frames consecutivos (ej. audio reproduciéndose en un dispositivo secundario no-default), activar suavemente el pulso fallback. También intentar `eMultimedia` si `eConsole` falla al inicializar.
- **Alternativa considerada:** Mantener solo el fallback cuando `samples_count == 0`. Se descartó porque cuando Windows envía frames en cero con `is_silent == false` o cuando el volumen es bajo, `samples_count > 0` bloqueaba el fallback y dejaba las ondas completamente quietas.

### 2. Detección universal de borde y tamaño de barra de tareas (`src-tauri/src/window_manager.rs` + `widget.css`)
- **Decisión:**
  1. **Cascada de detección de rectángulo de taskbar:** Para el monitor elegido (`rc_monitor` vs `rc_work` obtenidos vía `GetMonitorInfoW`):
     - Si `rc_work.top > rc_monitor.top` → Barra en **borde superior**: `top = rc_monitor.top`, `height = rc_work.top - rc_monitor.top`.
     - Si `rc_work.bottom < rc_monitor.bottom` → Barra en **borde inferior**: `top = rc_work.bottom`, `height = rc_monitor.bottom - rc_work.bottom`.
     - Si `rc_work == rc_monitor` (ocultamiento automático o falla de `rc_work`) → Consultar `GetWindowRect` de `Shell_TrayWnd` (monitor primario) o enumerar `Shell_SecondaryTrayWnd` buscando el que intersecta con el monitor elegido.
  2. **Alineación dentro de la barra (sin invadir la ventana adyacente):**
     - Aplicar un margen vertical interior (`inset = (2.0 * scale).round()`, mínimo 1–2 px) cuando la altura de la barra es estándar, o `height = taskbar_h_phys` con `padding` interno en CSS, garantizando `y_phys >= taskbar_top` y `y_phys + height_phys <= taskbar_bottom`.
     - En el lado derecho (`windows_side == "right"`), consultar `TrayNotifyWnd` dentro de `Shell_TrayWnd` y validar que `tray_rect.left > rc_monitor.left && tray_rect.right <= rc_monitor.right && (tray_rect.right - tray_rect.left) > 40`. Si es válido, anclar en `x = tray_rect.left - width_phys - margin_phys`; si no (ej. cambios internos de XAML en Windows 11), usar un offset derecho escalado seguro.
  3. **Layout ultra-compacto para barra Pequeña (`targetHeight <= 42`):**
     - En `AudioWidget.tsx` y `widget.css`, añadir una clase/estado `.is-ultra-compact` (o regla basada en `isEmbedded && targetHeight <= 42`) que ajuste:
       - `artworkSize = Math.max(22, Math.min(34, targetHeight - 8))`
       - Controles: `btn-play-pause` a `24x24 px`, `btn-prev`/`btn-next` a `18x18 px`, contenedor `.playback-controls-group` a `height: 26px` y fondo transparente/sutil para fusionarse con la barra.
       - Tipografía: título `11.5px` y artista `8.5px` con `line-height: 1.1`.
       - Fondo de `.audio-widget-card.is-embedded`: gradiente sutil translúcido con `border-radius: 6px` que se integre dentro de la barra en lugar de lucir como una píldora flotante gruesa.
  4. **Z-order reactivo:** Reducir el intervalo del vigilante de z-order (o verificar `GetForegroundWindow()` cada ~350 ms cuando `WINDOWS_EMBEDDED_ACTIVE == true` y reafirmar `HWND_TOPMOST | SWP_NOACTIVATE` inmediatamente si el foco está en `Shell_TrayWnd` o `Shell_SecondaryTrayWnd`).
- **Alternativa considerada:** `SetParent` directo a `Shell_TrayWnd`. Descartado por incompatibilidades documentadas de WebView2 con la arquitectura XAML Island de Windows 11.

### 3. Despacho directo WinRT GSMTC para controles multimedia (`src-tauri/src/media_controller.rs`)
- **Decisión:**
  - Crear un helper `dispatch_windows_gsmtc_action(action: WindowsMediaAction) -> bool` que ejecute en un hilo MTA (`RoInitialize(RO_INIT_MULTITHREADED)`):
    1. Obtener `GlobalSystemMediaTransportControlsSessionManager::RequestAsync().join()`.
    2. Seleccionar la sesión con `select_best_windows_session(&mgr)` (garantizando coherencia exacta con lo mostrado en el widget).
    3. Invocar:
       - `PlayPause` → `session.TryTogglePlayPauseAsync().and_then(|op| op.join())`
       - `Next` → `session.TrySkipNextAsync().and_then(|op| op.join())`
       - `Previous` → `session.TrySkipPreviousAsync().and_then(|op| op.join())`
    4. Actualizar también `perform_gsmtc_seek` para usar `select_best_windows_session(&mgr)` en vez de `mgr.GetCurrentSession()`.
  - Si `dispatch_windows_gsmtc_action` devuelve `false` (sin sesión o el reproductor rechaza el comando), ejecutar un fallback con `SendInput` (o `keybd_event` con `KEYEVENTF_EXTENDEDKEY = 0x0001`).
  - Ejecutar la acción de forma asíncrona en hilo dedicado (no bloquear el hilo UI de Tauri) y disparar `trigger_decoupled_query_delayed(150)` al terminar para refrescar el estado en la UI rápidamente.
- **Alternativa considerada:** Solo agregar `KEYEVENTF_EXTENDEDKEY` a `keybd_event`. Descartado porque las teclas globales siguen siendo interceptables por el foco del WebView2 o dirigidas a otra app distinta a la sesión seleccionada en el widget.

## Risks / Trade-offs

- **[Cambios internos de `TrayNotifyWnd` en compilaciones futuras de Windows 11]** → *Mitigación:* Validar los límites geométricos del `RECT` devuelto por `TrayNotifyWnd` antes de usarlo; si es inválido o cero, caer a un offset derecho proporcional a `scale_factor`.
- **[Latencia de WinRT COM al pulsar botones repetidamente]** → *Mitigación:* Ejecutar `dispatch_windows_gsmtc_action` en hilo MTA propio con `RoUninitialize()` limpio para no bloquear la UI de Tauri ni interferir con el bucle de sondeo `IS_QUERYING`.
- **[Visibilidad del espectro detrás de la carátula en barra Pequeña (~32 px)]** → *Mitigación:* En modo `isEmbedded` con barra pequeña, el canvas del espectro escala proporcionalmente (`scaleRatio = size / 52`) y queda contenido dentro de `overflow: hidden` de la tarjeta para nunca derramarse fuera de la barra de tareas.
