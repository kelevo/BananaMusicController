# Proposal

## Why

Tras rediseñar la identidad visual y la ventana de configuración en macOS (con modo Dark/Liquid Glass y estética minimalista `#0F0F0F` de Kelevo Estudio), la versión de Windows 11 necesita alcanzar paridad visual y de marca: actualizar los iconos oficiales del sistema y del System Tray eliminando todo rastro de los iconos anteriores, añadir la variante flotante **Acrílica** estilo Windows 11, incorporar un resplandor contrastante detrás de la carátula/título/artista en la barra de tareas, amplificar la animación de audio en modo embebido, renovar la ventana de ajustes al nuevo diseño oficial y limpiar/documentar los recursos en el `README.md`.

## What Changes

- **Icono general de Windows (Menú Inicio, `.exe`, ventana y recursos)**:
  - Generar todas las variantes requeridas (`.ico`, PNGs 32/64/128/256, `Square*.png`, `StoreLogo.png`, `public/icon.png`) a partir de `UI-UX-BananaMusicController/IconoDockTareasBlanco.svg` y eliminar todo rastro del icono anterior.
- **Icono del System Tray / menú desplegable de la barra de tareas en Windows**:
  - Generar las variantes del icono del área de notificaciones (`src-tauri/icons/tray.png`) a partir de `UI-UX-BananaMusicController/IconoBarraMenusTareasBlanco.svg` y eliminar todo rastro del icono anterior.
- **Estilo Acrílico Windows 11 y resplandor en barra de tareas**:
  - Añadir el campo persistente `windowsStyle` (`"normal" | "acrylic"`, por defecto `"normal"`) en `AppSettings` y `isAcrylic` en `EffectiveSettingsPayload`.
  - Implementar la variante **Acrílica** para el widget flotante en Windows 11 (cristal translúcido/acrílico estilo Windows 11 con borde especular sutil y tinte dinámico de la carátula, disponible únicamente en modo flotante/normal).
  - En el modo embebido en barra de tareas, añadir un resplandor suave y contrastante detrás de la carátula, título y artista (derivado de la carátula y contrastante con la animación) manteniendo integración limpia con la barra.
- **Rediseño de la ventana de Configuración en Windows**:
  - Adaptar la vista de Windows en `SettingsWindow` al diseño minimalista `#0F0F0F` mostrado en `ConfiguracionBananaMusicControllerWindows11.png`: logo `LogoCompletoBlanco.svg` arriba a la izquierda, 3 selectores segmentados (`Modo del reproductor`: `"Reproductor normal"` / `"En barra de tareas"`; `Estilo`: `"Normal"` / `"Acrilica"` con nota aclaratoria y deshabilitado cuando no está en modo normal; `Posición en la barra de tareas`: `"Izquierda"` / `"Derecha"`), selector de `Monitor` y logotipo de **Kelevo Estudio** (`LogoMinusOneKelevo.svg`) en la esquina inferior derecha.
- **Animación de audio más visible en barra de tareas**:
  - Amplificar la escala/amplitud de las ondas en `AudioWaveSpectrum` exclusivamente cuando el widget está embebido en la barra de tareas de Windows para que las ondas sean claramente perceptibles (pudiendo extenderse hacia arriba dentro del recorte natural de la barra sin salirse de ella).
- **Persistencia visual en barra de tareas al abrir paneles de Windows (Acciones Rápidas, Notificaciones, Menú Inicio)**:
  - Corregir el z-order del modo embebido en `src-tauri/src/window_manager.rs` para que el reproductor **no desaparezca** detrás de la barra de tareas al abrir el panel de Acciones Rápidas (brillo/Wi-Fi/volumen), el centro de notificaciones, el menú desbordado del tray o el Menú Inicio, manteniendo el foco intacto en dichos paneles (`SWP_NOACTIVATE`).
- **Limpieza de recursos y actualización de `README.md`**:
  - Mover `UI-UX-BananaMusicController/UIWindows/` a `./UIWindows/` en la raíz del repositorio (en paralelo con `./UIMacOS/`), conservar en `src/assets/branding/` solo los logos en uso y eliminar carpetas/archivos obsoletos (`UI-UX-BananaMusicController/`, `LogoBananaPlayer/`, iconos viejos sin uso).
  - Actualizar `README.md` incorporando la sección de vista previa de Windows 11 (`./UIWindows/Windows11.jpg` y `./UIWindows/ConfiguracionBananaMusicControllerWindows11.png`) y la documentación de las nuevas variantes.
  - **Nota explícita:** No se generarán instaladores `.exe` ni portables en esta fase; primero se probará en desarrollo (`npm run dev:all`).

## Capabilities

### New Capabilities
- `windows-acrylic-style-and-branding`: Variante visual acrílica estilo Windows 11 para el widget flotante, nuevos iconos oficiales de aplicación y System Tray en Windows, y organización limpia de recursos visuales y documentación de Windows 11.

### Modified Capabilities
- `settings-window-and-tray-config`: Actualizar la ventana de configuración en Windows al diseño minimalista `#0F0F0F` con logo completo, 3 selectores (`Modo del reproductor`, `Estilo` condicional, `Posición en la barra de tareas`), selector de monitor, firma gráfica de Kelevo Estudio y persistencia de `windowsStyle`.
- `windows-taskbar-embedded-player`: Incorporar resplandor contrastante detrás de carátula, título y artista en el modo embebido y amplificar la amplitud visible de la animación de audio dentro de los límites de la barra de tareas.

## Impact

- **Windows (10/11 x64)**:
  - **Iconos y recursos**: `src-tauri/icons/*` (`.ico`, PNGs de app, `Square*.png`, `StoreLogo.png`, `tray.png`), `public/icon.png`, `./UIWindows/`, limpieza de `UI-UX-BananaMusicController/`, `LogoBananaPlayer/` y logos obsoletos en `src/assets/branding/`.
  - **Backend Rust**: `src-tauri/src/settings.rs` (`windows_style` / `is_acrylic`), `src-tauri/src/window_manager.rs` (soporte de estilo acrílico en ventana flotante y dimensiones/estilo de ventana `settings` en Windows), `src-tauri/src/lib.rs` (verificación del icono `tray.png`).
  - **Frontend React/CSS**: `src/types/settings.ts`, `src/App.tsx`, `src/components/SettingsWindow.tsx`, `src/styles/settings.css`, `src/components/AudioWidget.tsx`, `src/components/ArtworkSection.tsx`, `src/components/AudioWaveSpectrum.tsx`, `src/styles/widget.css`.
  - **Documentación**: `README.md`.
- **macOS (12+ Apple Silicon / Intel)**:
  - **Sin regresiones funcionales ni visuales**: Se preservan intactos `icon.icns`, `tray@2x.png`, `dmg-background.png`, `./UIMacOS/`, la vista macOS de `SettingsWindow`, `macosMode`/`macosStyle` (Dark / Liquid Glass) y toda la lógica condicional `#[cfg(target_os = "macos")]`.
