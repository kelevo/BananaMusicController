# Tasks

## 1. Iconos Oficiales de Windows (App y System Tray)

- [x] 1.1 Generar todas las variantes del icono general de Windows (`src-tauri/icons/icon.ico`, `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`, `icon.png`, `Square*.png`, `StoreLogo.png` y `public/icon.png`) a partir de `UI-UX-BananaMusicController/IconoDockTareasBlanco.svg` preservando `icon.icns` y `dmg-background.png` de macOS, verificando que todos los archivos generados existan y tengan las dimensiones válidas.
- [x] 1.2 Generar el nuevo icono de System Tray de Windows (`src-tauri/icons/tray.png` en 64×64 con fondo transparente) a partir de `UI-UX-BananaMusicController/IconoBarraMenusTareasBlanco.svg` preservando `tray@2x.png` de macOS, verificando que `src-tauri/src/lib.rs` lo embeba correctamente con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 2. Configuración Persistente y Estilo Acrílico en Backend (`src-tauri/src/`)

- [x] 2.1 Añadir el campo `windows_style` (`"normal" | "acrylic"`, por defecto `"normal"`) con sanitización en `src-tauri/src/settings.rs` y el flag `is_acrylic` en `EffectiveSettingsPayload`, actualizando `src-tauri/src/window_manager.rs` para resolver `is_acrylic` exclusivamente en modo flotante de Windows y añadiendo pruebas unitarias verificadas con `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 2.2 Ajustar `open_settings_window` en `src-tauri/src/window_manager.rs` (y permisos `core:window:allow-close` en `src-tauri/capabilities/default.json`) para que la ventana de ajustes en Windows tenga tamaño adecuado (`~420×560`), barra de título oscura/personalizada limpia y cierre funcional sin alterar macOS, verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 2.3 Mejorar `start_windows_embedded_zorder_keeper` en `src-tauri/src/window_manager.rs` para detectar paneles del Shell de Windows (`Windows.UI.Core.CoreWindow`, `XamlExplorerHostIslandWindow`, `TopLevelWindowForOverflowXamlIsland`, `Shell_TrayWnd`, `Shell_SecondaryTrayWnd`) y comprobar con `GetWindow(..., GW_HWNDPREV)` si la barra quedó por encima del widget, reafirmando `HWND_TOPMOST | SWP_NOACTIVATE` al instante sin cerrar ni robar foco a Acciones Rápidas, Notificaciones o Menú Inicio, verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 3. Widget Acrílico Flotante, Resplandor Contrastante y Animación en Barra de Tareas

- [x] 3.1 Actualizar `src/types/settings.ts`, `src/App.tsx`, `src/components/AudioWidget.tsx` y `src/styles/widget.css` para soportar la variante **Acrílica** estilo Windows 11 (`is-acrylic`) en modo flotante (superficie acrílica translúcida con tinte dinámico de la carátula, borde especular sutil y controles sin fondo sólido) sin afectar macOS, verificando con `npm run build`.
- [x] 3.2 Incorporar en `.audio-widget-card.is-embedded` (`src/components/AudioWidget.tsx` y `src/styles/widget.css`) un resplandor suave y contrastante detrás de la carátula, título y artista derivado de la paleta de la carátula, verificando compilación limpia con `npm run build`.
- [x] 3.3 Amplificar la amplitud y escala del espectro de ondas en `src/components/ArtworkSection.tsx` y `src/components/AudioWaveSpectrum.tsx` exclusivamente cuando `isEmbedded` es `true`, permitiendo que la animación sea claramente perceptible hacia arriba y los lados dentro del recorte de la barra de tareas, verificando con `npm run build`.

## 4. Rediseño de la Ventana de Configuración en Windows

- [x] 4.1 Rediseñar la vista de Windows en `src/components/SettingsWindow.tsx` y `src/styles/settings.css` para replicar `ConfiguracionBananaMusicControllerWindows11.png`: fondo `#0F0F0F`, barra superior arrastrable con icono blanco + título + botón cerrar, `LogoCompletoBlanco.svg` alineado arriba a la izquierda, 3 switches (`Modo del reproductor`, `Estilo` solo habilitado en modo normal con nota aclaratoria, `Posición en la barra de tareas`), selector `Monitor` estilizado y logo de **Kelevo Estudio** (`LogoMinusOneKelevo.svg`) en la esquina inferior derecha, verificando con `npm run build`.

## 5. Organización de Recursos, Limpieza y Actualización de `README.md`

- [x] 5.1 Mover `UI-UX-BananaMusicController/UIWindows/` a `./UIWindows/` en la raíz del proyecto, copiar el icono blanco de barra/título si el frontend lo requiere a `src/assets/branding/`, y eliminar todos los activos y carpetas obsoletas sin uso (`UI-UX-BananaMusicController/`, `LogoBananaPlayer/`, `src/assets/branding/LogoCircular.png`, `src/assets/branding/LogoCuadrado.png`) tras comprobar cero referencias rotas en el código.
- [x] 5.2 Actualizar `README.md` añadiendo la sección de vista previa de **Windows 11** con `./UIWindows/Windows11.jpg` y `./UIWindows/ConfiguracionBananaMusicControllerWindows11.png` y documentando la variante Acrílica, el resplandor embebido, la ventana de configuración renovada y los nuevos iconos oficiales.

## 6. Verificación Integral (Sin Generar `.exe`)

- [x] 6.1 Ejecutar `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` y `cargo test --manifest-path src-tauri/Cargo.toml` confirmando cero errores y todas las pruebas en verde (sin generar instaladores `.exe` ni portables).
- [x] 6.2 Verificar manualmente en Windows 11 (`npm run dev:all`) los nuevos iconos (app y tray), el widget flotante en modo Normal y Acrílico, el resplandor y animación amplificada en barra de tareas y la nueva ventana de configuración.
