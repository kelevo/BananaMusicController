## Context

Actualmente Banana Music Controller cuenta con una única ventana transparente `main` (`330x86 px`, tarjeta interna `308x70 px`) definida en `src-tauri/tauri.conf.json`, un System Tray con 3 acciones (`Mostrar / Ocultar`, `Alinear a la esquina`, `Cerrar`) en `src-tauri/src/lib.rs`, y utilidades de posicionamiento en `src-tauri/src/window_manager.rs`. Véase `proposal.md` para la motivación y las nuevas capacidades requeridas.

## Goals / Non-Goals

**Goals:**
- Implementar un sistema ligero de configuración persistente (`settings.json`) en Rust sincronizado vía IPC con el frontend.
- Detectar dinámicamente la altura del Dock en macOS y adaptar la altura y proporción del mini reproductor sin romper la estética ni la animación del espectro.
- Embeber visualmente el reproductor en la barra de tareas de Windows 11/10 (lado izquierdo o derecho, en el monitor seleccionado) de forma estable y sin inyectar código en `explorer.exe`.
- Proveer una ventana de configuración limpia, específica por SO, accesible desde el icono del tray/barra de menús y con el crédito requerido en la esquina inferior derecha.

**Non-Goals:**
- No se construyen instaladores `.dmg` ni `.exe` durante esta fase (se generarán tras pruebas manuales).
- No se inyectarán DLLs ni se usará `SetParent` directo dentro del proceso `explorer.exe` en Windows 11 (causa inestabilidad con WebView2 y la taskbar XAML moderna).
- No se agregan preferencias adicionales en macOS fuera de alternar entre Reproductor Normal y Mini Reproductor.

## Decisions

### 1. Modelo de Configuración y Persistencia (`src-tauri/src/settings.rs`)
- **Decisión:** Guardar un archivo JSON (`settings.json`) en `app.path().app_config_dir()` usando `serde` y `serde_json` (ya presentes en `Cargo.toml`), con estado en memoria protegido por `Mutex<AppSettings>`.
- **Estructura:**
  ```rust
  pub struct AppSettings {
      pub macos_mode: String,        // "normal" | "mini"
      pub windows_mode: String,      // "floating" | "embedded"
      pub windows_side: String,      // "left" | "right"
      pub windows_monitor_id: String // "primary" o identificador/índice del monitor
  }
  ```
- **Alternativa considerada:** Usar `tauri-plugin-store`. Se descartó para evitar agregar una dependencia extra en Rust y JS cuando el esquema es de 4 campos simples y ya disponemos de `serde_json` + `app_config_dir()`.

### 2. Ventana de Configuración y Estrategia de Acceso desde Tray
- **Decisión:** Crear la ventana secundaria `settings` bajo demanda con `WebviewWindowBuilder` apuntando a `index.html?view=settings` (en producción `WebviewUrl::App("index.html?view=settings".into())`), de modo que no consuma RAM cuando está cerrada. Si ya existe, se enfoca y muestra.
- **Acceso en macOS:** Nueva opción `"Configuración"` en el menú contextual (clic derecho) del icono de la barra de menús.
- **Acceso en Windows (estrategia mejorada):**
  - Clic derecho en el icono del System Tray: menú con `"Mostrar / Ocultar"`, `"Configuración"`, `"Alinear a la esquina"` (solo relevante en modo flotante) y `"Cerrar"`.
  - Clic izquierdo en el icono del System Tray: si está en modo flotante alterna visibilidad como hasta ahora; además, en modo embebido también permite abrir directamente `"Configuración"` o alternar visibilidad de forma predecible. Mantener `"Configuración"` siempre accesible con clic derecho (y en el menú contextual del propio widget) garantiza consistencia total con las expectativas de Windows.
- **Créditos:** Pie de página fijo en `SettingsWindow` con `text-align: right` en la esquina inferior derecha mostrando exactamente `"Creado con amor por Patrick J. Hernandez"`.

### 3. Detección de Altura del Dock en macOS (`window_manager.rs`)
- **Decisión:** Resolver la altura del Dock en dos pasos:
  1. Consultar la altura reservada del Dock comparando la geometría completa del monitor principal con el área visible (o vía AppleScript/CoreGraphics/`defaults read com.apple.dock tilesize`).
  2. Si el Dock está visible en la parte inferior, usar la altura real medida (`frame.height - visibleFrame.height - menuBarHeight`, o fallback `tilesize + 16` pt); si tiene `autohide = true` o está en un lateral, leer `defaults read com.apple.dock tilesize` (valor por defecto de macOS: `48`–`64` pt) sumando el margen del marco del Dock (`+16` pt).
  3. Aplicar un *clamp* seguro (`44 px` mínimo a `86 px` máximo en píxeles lógicos) para garantizar legibilidad del texto y botones.
- **Layout en Frontend:** Enviar la altura calculada (`dockHeight`) junto con el modo al frontend para setear la variable CSS `--widget-height`. Cuando `mode === "mini"`, `AudioWidget` oculta `.widget-bottom-row` (`ProgressBar`), ajusta el tamaño de la carátula (`height - 14px`) y centra verticalmente la fila de título/artista + controles.

### 4. Reproductor Embebido en Barra de Tareas en Windows (`window_manager.rs`)
- **Decisión:** Implementar anclaje *overlay topmost* sincronizado con la geometría real de la barra de tareas del monitor elegido:
  - Enumerar monitores con `window.available_monitors()` (y/o `EnumDisplayMonitors` + `GetMonitorInfoW`), devolviendo nombre amigable (`Monitor 1 (Principal) - 1920x1080`, `Monitor 2 - 2560x1440`) e identificador estable.
  - Calcular la banda exacta de la barra de tareas del monitor elegido a partir de `rc_monitor` vs `rc_work` (altura = `rc_monitor.bottom - rc_work.bottom`, fallback `48 * scale_factor`).
  - Dimensionar la ventana principal a `ancho_embebido` (~`276 * scale_factor`) × `altura_taskbar` y posicionarla:
    - **Izquierda (`left`):** `x = rc_monitor.left + offset_izquierdo` (margen configurable/seguro de ~12px; si la barra está alineada a la izquierda se puede ajustar o ubicar junto al borde izquierdo disponible).
    - **Derecha (`right`):** `x = rc_monitor.right - ancho_embebido - offset_tray` (dejando espacio reservado para el reloj y System Tray, consultando `TrayNotifyWnd` dentro de `Shell_TrayWnd` cuando está en el monitor principal, o margen seguro en secundarios).
  - Aplicar `SetWindowPos(..., HWND_TOPMOST, ..., SWP_NOACTIVATE)` + `WS_EX_TOOLWINDOW` y un temporizador ligero (~1.5s, solo activo en modo embebido) que re-asegura el z-order *topmost* cuando el usuario hace clic en la barra de tareas de Windows.
  - En modo embebido, `AudioWidget` deshabilita `startDragging()` y oculta `ProgressBar`, usando fondo transparente o sutilmente integrado para fusionarse con la barra de tareas.
- **Alternativa considerada:** `SetParent(hwnd, Shell_TrayWnd)` (DeskBand / child window). Descartado porque en Windows 11 la barra de tareas usa XAML Islands y `SetParent` con WebView2 provoca congelamientos de entrada, parpadeos al cambiar de escritorio virtual y fallos al reiniciar `explorer.exe`.

### 5. Dinámica Adaptativa del Visualizador de Audio (AGC + Transitorios + Multi-Banda)
- **Decisión:**
  1. **Normalización adaptativa (AGC) y detección de transitorios en `src-tauri/src/audio_visualizer.rs` (macOS y Windows):**
     - Mantener por banda una envolvente lenta de referencia (`rolling_avg` / `rolling_peak` con piso mínimo anti-ruido) para normalizar la señal a la sonoridad real de la pista en curso.
     - Calcular el valor emitido combinando una componente base moderada (~35%) más el **exceso transitorio** sobre el promedio reciente (~65%), evitando que pistas con bajos sostenidos o alto volumen queden saturadas en `1.0`.
     - Acelerar la tasa de decaimiento (*release*) de `0.16` a `~0.38` y conservar un ataque ágil (`~0.75`) para que las alas suban en cada golpe de bombo y bajen visiblemente entre golpes.
  2. **Curva no lineal (gamma) y respuesta multi-banda en `src/components/AudioWaveSpectrum.tsx`:**
     - Aplicar una curva de potencia (`Math.pow(val, 1.5)`) y suavizado asimétrico (subida rápida, bajada ágil) para reservar la máxima extensión de las alas exclusivamente a picos reales del ritmo.
     - Mapear las 3 capas concéntricas de forma diferenciada:
       - **Capa exterior (`waveOuter`):** impulsada principalmente por el golpe de `bass` (bombo/sub-bajo).
       - **Capa intermedia (`waveMiddle`):** combinación de `bass` (60%) + `mid` (40%, voces y melodía).
       - **Capa interior (`waveInner`):** combinación de `mid` (55%) + `treble` (45%, percusión y brillo), aportando movimiento orgánico incluso en pasajes sin bombo fuerte.
- **Alternativa considerada:** Solo reducir el multiplicador fijo (`* 14.0` → `* 6.0`). Descartado porque haría que canciones suaves apenas se muevan mientras las canciones muy comprimidas seguirían saturando; el AGC + transitorios adapta automáticamente el rango dinámico a cualquier género y volumen.

## Risks / Trade-offs

- **[Canciones muy silenciosas vs. muy comprimidas en el AGC]** → Un piso de ruido demasiado bajo amplificaría ruido ambiental en pausas silenciosas; un piso demasiado alto restaría sensibilidad a pistas suaves. *Mitigación:* Fijar un *noise floor* mínimo conservador (`~0.015` RMS) y decaimiento gradual del pico de referencia (`rolling_peak *= 0.992`) para adaptarse en ~2–3 segundos sin amplificar silencio.

- **[Z-order en barra de tareas de Windows 11]** → Al hacer clic directamente en la barra de tareas de Windows, el sistema puede elevar `Shell_TrayWnd` momentáneamente sobre ventanas `HWND_TOPMOST`. *Mitigación:* Reafirmar `HWND_TOPMOST` con `SWP_NOACTIVATE` periódicamente cuando el modo embebido está activo, sin robar el foco del usuario.
- **[Diferentes posiciones del botón Inicio en Windows 11 (centrado vs izquierda)]** → Si el usuario tiene el menú Inicio alineado a la izquierda en Windows 11, el extremo izquierdo puede tener los iconos de Inicio/Búsqueda. *Mitigación:* En el monitor principal, calcular el área libre a la derecha de `MSTaskSwWClass` / `TrayNotifyWnd` cuando estén disponibles y usar márgenes seguros predecibles; documentar que el lado derecho (junto al System Tray) suele tener siempre espacio libre con el menú centrado por defecto.
- **[Cambios dinámicos del tamaño del Dock en macOS]** → Si el usuario cambia el tamaño del Dock mientras la app está abierta en modo mini, la altura no cambiaría hasta volver a consultar. *Mitigación:* Re-evaluar la altura del Dock cada vez que se activa el modo mini y al cambiar configuración o mostrar la ventana.
- **[Desconexión de monitor secundario en Windows]** → Si el monitor seleccionado se desconecta, las coordenadas quedarían fuera de pantalla. *Mitigación:* Validar existencia del monitor al aplicar/refrescar posición y hacer fallback automático al monitor principal.
