## Why

Los usuarios de escritorio buscan una alternativa aún más discreta e integrada al sistema operativo que el widget flotante actual (`330x86 px`): en macOS desean un mini reproductor que iguale exactamente la altura del Dock del usuario, y en Windows desean un reproductor embebido directamente en la barra de tareas con ubicación y monitor configurables. Para alternar entre el modo normal y estos nuevos modos sin editar archivos manualmente, es necesario incorporar una ventana de configuración accesible desde la barra de menús / System Tray.

## What Changes

- **Modo Mini Reproductor para macOS:** Se agrega un modo compacto que consulta dinámicamente la altura configurada del Dock de macOS y ajusta la altura del widget y su ventana a esa misma medida. Oculta la barra de progreso y conserva únicamente la carátula circular con su animación reactiva, el título/intérprete y los botones de anterior, play/pause y siguiente.
- **Modo Reproductor Embebido en Barra de Tareas para Windows:** Se agrega un modo compacto integrado visualmente en la barra de tareas de Windows (*Taskbar*), posicionado dinámicamente a la izquierda o a la derecha y en el monitor elegido por el usuario. Conserva carátula con animación, título/intérprete y botones de control, eliminando la barra de progreso.
- **Menú y Ventana de Configuración Multiplataforma:**
  - **macOS:** Nueva opción `"Configuración"` en el menú contextual (clic derecho) del icono de la barra de menús superior. La ventana permite alternar únicamente entre **Reproductor Normal** y **Mini Reproductor**, e incluye en la parte inferior derecha el crédito `"Creado con amor por Patrick J. Hernandez"`.
  - **Windows:** Nueva opción `"Configuración"` en el menú del icono del System Tray (y acceso rápido opcional desde el tray) que abre la ventana de configuración para alternar entre **Reproductor Flotante (Normal)** y **Reproductor Embebido en Barra de Tareas**, elegir el **lado** (Izquierda / Derecha) y seleccionar el **monitor** destino, incluyendo en la parte inferior derecha `"Creado con amor por Patrick J. Hernandez"`.
- **Persistencia de Preferencias:** Se guardan las preferencias del usuario localmente (`settings.json` en el directorio de configuración de la app) para restaurar el modo, lado y monitor elegidos al iniciar la aplicación.
- **Calibración Dinámica del Visualizador de Audio (Anti-Saturación + Multi-Banda):** Se reemplaza la ganancia fija rígida en `audio_visualizer.rs` por un control automático de ganancia (AGC) con detección de transitorios y decaimiento (release) más ágil, y se incorporan las bandas `mid` y `treble` además de `bass` en `AudioWaveSpectrum.tsx` para que las alas laterales suban y bajen claramente con el ritmo sin quedarse clavadas en el máximo durante canciones con bajos sostenidos.

## Capabilities

### New Capabilities
- `macos-dock-mini-player`: Modo mini reproductor para macOS con detección de altura del Dock y layout compacto sin barra de progreso.
- `windows-taskbar-embedded-player`: Modo reproductor embebido en la barra de tareas de Windows con posición izquierda/derecha y selección de monitor sin barra de progreso.
- `settings-window-and-tray-config`: Acceso a configuración desde la barra de menús / System Tray, ventana de configuración adaptada por sistema operativo, persistencia de preferencias y créditos.

### Modified Capabilities
- `tray-only-and-audio-visualizer`: Refinamiento de la dinámica del visualizador de audio para incorporar normalización adaptativa (AGC + detección de transitorios), decaimiento ágil y respuesta multi-banda (`bass`, `mid`, `treble`) evitando la saturación sostenida de las alas.

## Impact

- **Impacto en macOS:**
  - `src-tauri/src/lib.rs`: Nueva entrada `"Configuración"` en el menú del Tray y apertura/enfoque de la ventana secundaria `settings`.
  - `src-tauri/src/window_manager.rs`: Detección de la altura efectiva del Dock de macOS (lectura de `com.apple.dock` / `NSScreen.visibleFrame` vs `frame`), redimensionado dinámico de la ventana principal entre modo normal y modo mini, y ajuste proporcional del layout.
  - `src-tauri/src/audio_visualizer.rs`: Reemplazo del multiplicador fijo (`* 14.0`) por envolvente AGC + detección de transitorios y release más ágil en CoreAudio (`cpal`).
  - Frontend (`src/components/AudioWidget.tsx`, `src/components/AudioWaveSpectrum.tsx`, `src/styles/widget.css`, nueva vista de configuración): Renderizado condicional sin `ProgressBar` en modo mini, escalado proporcional a la altura del Dock, curva gamma + respuesta multi-banda (`bass`/`mid`/`treble`) en el espectro y ventana de configuración con selector Normal / Mini.
- **Impacto en Windows:**
  - `src-tauri/src/lib.rs`: Nueva entrada `"Configuración"` en el menú del System Tray y gestión de la ventana `settings`.
  - `src-tauri/src/window_manager.rs`: Enumeración de monitores disponibles (`EnumDisplayMonitors` / API de monitores de Tauri), cálculo de geometría de la barra de tareas (`rc_monitor` vs `rc_work` / `Shell_TrayWnd` y `Shell_SecondaryTrayWnd`), anclaje y mantenimiento *topmost* del reproductor embebido en el lado izquierdo o derecho del monitor elegido, deshabilitando el arrastre libre mientras esté embebido.
  - `src-tauri/src/audio_visualizer.rs`: Aplicación de la misma normalización adaptativa (AGC + transitorios + release ágil) en WASAPI Loopback para evitar saturación sostenida.
  - Frontend (`src/components/AudioWidget.tsx`, `src/components/AudioWaveSpectrum.tsx`, `src/styles/widget.css`, nueva vista de configuración): Modo embebido sin `ProgressBar` adaptado a la altura de la barra de tareas, espectro multi-banda con dinámica real y controles de configuración para modo (Flotante / Embebido), lado (Izquierda / Derecha) y monitor.
- **Impacto compartido (macOS & Windows):**
  - Nuevo módulo Rust de persistencia de configuración (`src-tauri/src/settings.rs`) y comandos IPC (`get_app_settings`, `update_app_settings`, `open_settings_window`, `list_monitors`, `get_platform_info`).
  - Configuración de ventana secundaria `settings` en Tauri (creación bajo demanda con `WebviewWindowBuilder`) y enrutamiento ligero en `src/App.tsx` (por ejemplo vía query param `?view=settings` o `getCurrentWindow().label`).
