# Design

## Context

Véase `proposal.md` para la motivación y el alcance completo de los cinco ajustes de Windows 11, limpieza de activos y actualización de documentación. El proyecto ya implementó en macOS una identidad minimalista `#0F0F0F` (`LogoCompletoBlanco.svg`, `LogoMinusOneKelevo.svg`, selectores tipo píldora blanca y variante Liquid Glass). Windows aún conserva el estilo anterior en `SettingsWindow.tsx`, el icono previo en `src-tauri/icons/`, únicamente el estilo oscuro en modo flotante y una amplitud reducida del espectro al escalar la carátula en la barra de tareas.

## Goals / Non-Goals

**Goals:**
- Reemplazar íntegramente el icono de aplicación y el icono de System Tray en Windows a partir de los nuevos SVGs oficiales eliminando todo rastro previo.
- Incorporar la variante flotante **Acrílica** estilo Windows 11 (con fallback limpio) y el resplandor contrastante en modo embebido en barra de tareas.
- Renovar la ventana de configuración de Windows al diseño oficial (`ConfiguracionBananaMusicControllerWindows11.png`) con los 3 switches (`Modo del reproductor`, `Estilo`, `Posición en la barra de tareas`), selector de `Monitor` y logo de Kelevo Estudio.
- Aumentar la visibilidad de la animación de ondas en la barra de tareas sin desbordar el recorte de la barra.
- Dejar el árbol de recursos limpio (`./UIWindows/`, `./UIMacOS/`, `src/assets/branding/`) y documentar Windows 11 en `README.md`.

**Non-Goals:**
- No generar binarios `.exe` (ni instalador NSIS ni portable) en esta iteración hasta que el usuario pruebe con `npm run dev:all`.
- No modificar el comportamiento ni los recursos propios de macOS (`icon.icns`, `tray@2x.png`, `dmg-background.png`, `UIMacOS/`, vista macOS de `SettingsWindow`).

## Decisions

### 1. Generación de iconos Windows desde SVGs oficiales y limpieza de rastros
- **Decisión:** Renderizar `UI-UX-BananaMusicController/IconoDockTareasBlanco.svg` a PNG de alta resolución (`1024×1024`) y generar con `npx tauri icon` (o script Node/Sharp/Canvas/PowerShell) todas las variantes Windows (`icon.ico` multi-resolución 16/24/32/48/64/128/256, `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`, `icon.png`, `Square*.png`, `StoreLogo.png` y `public/icon.png`), preservando `icon.icns` y `dmg-background.png` de macOS. Para el System Tray de Windows, rasterizar `UI-UX-BananaMusicController/IconoBarraMenusTareasBlanco.svg` en `src-tauri/icons/tray.png` (64×64 con padding limpio y fondo transparente) sin alterar `tray@2x.png` de macOS.
- **Limpieza de recursos:** Mover `UI-UX-BananaMusicController/UIWindows/` a `./UIWindows/` en la raíz del proyecto, verificar que `LogoCompletoBlanco.svg` y `LogoMinusOneKelevo.svg` ya estén en `src/assets/branding/`, eliminar `UI-UX-BananaMusicController/`, `LogoBananaPlayer/` y los logos obsoletos `src/assets/branding/LogoCircular.png` y `src/assets/branding/LogoCuadrado.png` (previa comprobación con búsqueda de referencias en el código).

### 2. Estilo Acrílico Windows 11 (Flotante) y Resplandor Contrastante (Barra de Tareas)
- **Decisión (Backend + Estado):**
  - Añadir `windows_style: String` (`"normal" | "acrylic"`, default `"normal"`) a `AppSettings` en `src-tauri/src/settings.rs` (con sanitización y pruebas unitarias) y `is_acrylic: bool` en `EffectiveSettingsPayload` (solo `true` cuando `platform == "windows" && windows_mode == "floating" && windows_style == "acrylic"`).
  - En `src-tauri/src/window_manager.rs` (Windows), al activar `is_acrylic`, aplicar blur acrílico nativo sobre la ventana transparente `main` vía `window-vibrancy` (que ya está en el árbol de dependencias o vía `SetWindowCompositionAttribute` / `DwmSetWindowAttribute` con `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`) o un efecto acrílico WebView2 limpio con `backdrop-filter: blur(22px) saturate(165%)` + fondo translúcido oscuro tintado con `--accent-color` + borde especular `1px solid rgba(255, 255, 255, 0.14)` para evitar artefactos cuadrados de esquinas en Windows 11 con ventanas transparentes redondeadas.
    - *Nota técnica:* En Windows 11, `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)` sobre una ventana `transparent: true` con `border-radius: 18px` y padding exterior (`#root { padding: 8px 10px }`) genera un rectángulo difuminado alrededor de la píldora si el área transparente del WebView es mayor que la tarjeta. Para lograr el aspecto impecable de `Windows11.jpg` (píldora redondeada sin halos cuadrados externos), combinaremos:
      1. En el frontend `.audio-widget-card.is-acrylic`: fondo acrílico translúcido multicapa (`linear-gradient(90deg, rgba(accent, 0.34) 0%, rgba(20, 20, 24, 0.56) 38%, rgba(18, 18, 22, 0.62) 100%)`), `backdrop-filter: blur(20px) saturate(160%)`, borde especular fino (`1px solid rgba(255, 255, 255, 0.14)`), sombra suave interna y botones sin fondo sólido (`background: transparent`).
      2. En el backend Windows, si se activa vibrancia nativa, limitarla únicamente cuando la ventana coincide 1:1 con la píldora o mantener la composición transparente limpia para preservar esquinas redondeadas perfectas y las ondas sin recortes.
- **Decisión (Resplandor contrastante en barra de tareas):**
  - En `.audio-widget-card.is-embedded`, añadir un pseudo-elemento `::before` detrás de carátula, título y artista (`z-index: 0`, `pointer-events: none`) con un `radial-gradient` elíptico suave que se desvanece a `transparent` antes de los bordes del contenedor.
  - Calcular un color contrastante derivado de la paleta extraída (`palette.waveOuter` / `accentColor` con ligera elevación de luminosidad/saturación o tono armónico complementario sutil desde `colorExtractor.ts` / CSS `--embedded-glow`) para que destaque tanto sobre la barra oscura como frente a la carátula y las ondas.

### 3. Rediseño de la Ventana de Configuración en Windows (`SettingsWindow.tsx` + `settings.css`)
- **Decisión:**
  - Unificar la estética de Windows con el sistema minimalista `#0F0F0F` de macOS siguiendo fielmente `ConfiguracionBananaMusicControllerWindows11.png`:
    - Ventana `settings` en Windows dimensionada a `420 × 560` (suficiente para logo + 3 switches + nota + select de monitor + footer Kelevo sin scroll) con barra de título oscura/personalizada (`decorations: false` con titlebar arrastrable con icono blanco + `"Banana Music Controller"` + botón `×` de cierre, igual a la captura de referencia).
    - **Logo superior izquierdo:** `LogoCompletoBlanco.svg`.
    - **Switch 1 — `Modo del reproductor`:** `"Reproductor normal"` (`floating`) | `"En barra de tareas"` (`embedded`).
    - **Switch 2 — `Estilo`:** `"Normal"` (`normal`) | `"Acrilica"` (`acrylic`). Visible siempre en Windows, pero visualmente atenuado y deshabilitado cuando `windowsMode === "embedded"`, acompañado de la nota `"El estilo acrílico solo está disponible cuando el reproductor está en modo normal"`.
    - **Switch 3 — `Posición en la barra de tareas`:** `"Izquierda"` (`left`) | `"Derecha"` (`right`) (deshabilitado visualmente si está en modo normal o siempre configurable para cuando active barra de tareas).
    - **Selector `Monitor`:** `<select>` con fondo `#0F0F0F`, borde `1px solid rgba(255, 255, 255, 0.28)`, `border-radius: 13px` y flecha minimalista.
    - **Footer inferior derecho:** `LogoMinusOneKelevo.svg` (**KELEVO | ESTUDIO**).

### 4. Amplificación de la animación de audio en la barra de tareas (`AudioWaveSpectrum.tsx`)
- **Decisión:**
  - Pasar la prop `isEmbedded?: boolean` desde `AudioWidget` → `ArtworkSection` → `AudioWaveSpectrum`.
  - Cuando `isEmbedded` es `true`, aplicar un factor de amplificación (`embeddedBoost = 1.9`) sobre `maxAmp` y ampliar `canvasSize` a `Math.round(size * 3.0)` (manteniendo `overflow: hidden` en `.audio-widget-card.is-embedded` para que las ondas crezcan con energía hacia arriba y los lados pero queden recortadas limpiamente al borde exacto de la barra de tareas sin sobresalir fuera de ella).

### 5. Persistencia de z-order sobre la barra de tareas al abrir paneles del Shell de Windows (`window_manager.rs`)
- **Causa observada:** Al abrir el panel de Acciones Rápidas (brillo/Wi-Fi/volumen), Centro de Notificaciones, menú desbordado del tray o Menú Inicio en Windows 11, el Shell (`ShellExperienceHost` / `StartMenuExperienceHost`) eleva `Shell_TrayWnd` en el z-order por encima de ventanas `HWND_TOPMOST` estándar, y `GetForegroundWindow()` pasa a ser una clase XAML del shell (`Windows.UI.Core.CoreWindow`, `XamlExplorerHostIslandWindow`, `TopLevelWindowForOverflowXamlIsland`), haciendo que el reproductor desaparezca hasta que se cierra el panel.
- **Decisión:**
  - En `start_windows_embedded_zorder_keeper`, ampliar la detección de ventanas activas del Shell (`Shell_TrayWnd`, `Shell_SecondaryTrayWnd`, `Windows.UI.Core.CoreWindow`, `XamlExplorerHostIslandWindow`, `TopLevelWindowForOverflowXamlIsland`) y comprobar directamente en el z-order si `Shell_TrayWnd` (o `Shell_SecondaryTrayWnd`) quedó por encima de nuestro `hwnd` (recorriendo `GetWindow(hwnd, GW_HWNDPREV)`).
  - Cuando la barra quede por encima, re-elevar inmediatamente nuestra ventana con `SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)` (con un intervalo ágil de ~180–250ms mientras el modo embebido está activo). El flag `SWP_NOACTIVATE` garantiza que el panel de Windows (Acciones Rápidas, Notificaciones o Inicio) **no pierda foco ni se cierre**.

## Risks / Trade-offs

- **[Icono `tray.png` en tema claro vs oscuro de Windows 11]** → Un icono blanco puro tiene máximo contraste en la barra oscura de Windows 11 (estándar del usuario), pero puede tener menor contraste en tema claro. *Mitigación:* Generar `tray.png` fielmente desde `IconoBarraMenusTareasBlanco.svg` como solicitó explícitamente el usuario, con trazo limpio y antialiasing a 64×64.
- **[Eliminación de carpetas `UI-UX-BananaMusicController/` y `LogoBananaPlayer/`]** → Si alguna referencia en `README.md`, `index.html` o componentes apuntara a esos archivos, se rompería el build. *Mitigación:* Mover primero `UIWindows/` a la raíz, regenerar iconos y ejecutar búsqueda global de referencias + `npm run build` + `cargo check` tras la limpieza.
- **[Ventana `settings` sin decoraciones nativas en Windows]** → Requiere botón de cierre explícito (`getCurrentWindow().close()`) y región arrastrable (`data-tauri-drag-region`) para que la experiencia sea idéntica a la captura. *Mitigación:* Incluir titlebar minimalista con icono, título arrastrable y botón `×` con permiso `core:window:allow-close` en `capabilities/default.json`.
