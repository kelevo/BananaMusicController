## Why

Banana Music Controller evoluciona su identidad visual en macOS hacia una estética minimalista alineada con macOS 26/27 (Liquid Glass nativo) y la nueva marca de Kelevo Estudio. Este cambio renueva completamente la ventana de configuración, incorpora el estilo nativo **Liquid Glass** junto al modo **Dark**, fija un tamaño compacto consistente para el mini reproductor, actualiza todos los iconos oficiales de macOS (app, barra de menús, fuentes multimedia e instalador DMG) y añade el nuevo banner al `README.md`, manteniendo intacto el comportamiento de Windows.

## What Changes

1. **Ventana de Configuración minimalista para macOS:**
   - Nuevo fondo `#0F0F0F` con el logotipo renovado `LogoCompletoBlanco.svg` en la parte superior.
   - Selector **Modo del reproductor** (`Reproductor normal` | `Reproductor mini`) y nuevo selector **Estilo** (`Dark` | `Liquidglass`) con cápsulas minimalistas (botón activo blanco `#FFFFFF` con texto oscuro `#0F0F0F`).
   - Pie de ventana con el logotipo de Kelevo Estudio (`LogoMinusOneKelevo.svg`) en la esquina inferior derecha en sustitución del texto plano en macOS.
2. **Estilo nativo Liquid Glass en macOS:**
   - Implementación del estilo **Liquid Glass** utilizando la API nativa de macOS (`NSGlassEffectView` mediante `window-vibrancy`, con fallback a `NSVisualEffectView` en versiones anteriores) tanto en el **Reproductor normal** como en el **Reproductor mini**, alternable en tiempo real con el estilo **Dark** y persistido en `settings.json`.
3. **Reproductor Mini con altura fija en macOS:**
   - Se deja de acoplar dinámicamente al tamaño del Dock; adopta una altura fija consistente (~10% menor a la anterior: **`52 px`**) para lograr una proporción limpia y estable en ambos estilos (`Dark` y `Liquidglass`).
4. **Nuevos iconos de fuentes multimedia en macOS:**
   - Apple Music: reemplazar `src/assets/icons/icono_music.png` por `IconoAppleMusic.png`.
   - Safari: reemplazar `src/assets/icons/icono_safari.png` por `IconoSafari.png`.
5. **Nuevos iconos oficiales de la app y barra de menús en macOS:**
   - Barra de menús (Tray): generar `tray.png` y `tray@2x.png` desde `IconoBarraMenusTareasBlanco.svg`.
   - Icono oficial de la app / Dock / Aplicaciones: generar todo el set oficial de macOS (`icon.icns` y PNGs en dimensiones requeridas) desde `IconoDockTareasBlanco.svg`.
6. **Diseño renovado del instalador DMG:**
   - Configurar `bundle.macOS.dmg` en `tauri.conf.json` con imagen de fondo personalizada `#0F0F0F` (`Arrastra a Banana Music Controller hacia tu carpeta de apps` centrado, flecha `←`, logotipo de Kelevo Estudio abajo a la derecha) y coordenadas exactas para la carpeta `/Applications` (izquierda) y la app (derecha). *(No se genera el `.dmg` todavía hasta probar).*
7. **Banner principal en `README.md`:**
   - Mover `Demostracion.svg` a la carpeta de branding y colocarlo como banner principal al inicio de `README.md`.
8. **Organización y limpieza de assets:**
   - Mover los assets definitivos a sus ubicaciones del proyecto y eliminar **únicamente** `UI-UX-BananaMusicController/UIMacOS/`, conservando `UI-UX-BananaMusicController/UIWindows/` y las variantes negras para el futuro rediseño de Windows.

## Capabilities

### New Capabilities
- `macos-liquid-glass-and-branding`: Estilo visual nativo Liquid Glass (`Dark` vs `Liquidglass`) en macOS, nuevos iconos de fuentes (Apple Music y Safari), set oficial de iconos de app/tray, configuración personalizada del instalador DMG y banner del `README.md`.

### Modified Capabilities
- `macos-dock-mini-player`: El mini reproductor de macOS pasa de medir dinámicamente la altura del Dock a utilizar una altura fija compacta (`52 px`, ~10% menor) compatible con los estilos `Dark` y `Liquidglass`.
- `settings-window-and-tray-config`: En macOS, la ventana de configuración adopta diseño minimalista `#0F0F0F` con `LogoCompletoBlanco.svg`, agrega el selector de estilo (`Dark` | `Liquidglass`) persistido en `settings.json`, y muestra `LogoMinusOneKelevo.svg` en la esquina inferior derecha.

## Impact

- **Impacto en macOS:**
  - `src-tauri/Cargo.toml`: Añadir crate `window-vibrancy` bajo `[target.'cfg(target_os = "macos")'.dependencies]`.
  - `src-tauri/tauri.conf.json`: Activar `"macOSPrivateApi": true` y configurar `bundle.macOS.dmg` (`background`, `windowSize`, `appPosition`, `applicationFolderPosition`).
  - `src-tauri/src/settings.rs`: Agregar campo `macos_style: String` (`"dark"` | `"liquidglass"`) a `AppSettings` y `EffectiveSettingsPayload`.
  - `src-tauri/src/window_manager.rs`: Fijar altura del mini reproductor en `52 px`, aplicar/limpiar `NSGlassEffectView` (Liquid Glass) según `macos_style` y ajustar dimensiones de la ventana `settings` para el diseño minimalista.
  - `src/components/SettingsWindow.tsx` y `src/styles/settings.css`: Rediseño minimalista `#0F0F0F` exclusivo para macOS con `LogoCompletoBlanco.svg`, selectores Modo + Estilo y `LogoMinusOneKelevo.svg`.
  - `src/components/AudioWidget.tsx`, `src/App.tsx` y `src/styles/widget.css`: Soporte de clase `is-liquid-glass` (sin padding externo en `#root` para alinear el borde especular nativo de `NSGlassEffectView` con la píldora, tinte dinámico translúcido del color de la carátula) tanto en Normal como en Mini.
  - `src/assets/branding/`, `src/assets/icons/`, `src-tauri/icons/`, `README.md`: Nuevos assets oficiales y eliminación de `UI-UX-BananaMusicController/UIMacOS/`.
- **Impacto en Windows:**
  - Ningún cambio visual ni funcional en Windows. El campo `macos_style` se ignora en Windows, la ventana de configuración de Windows conserva sus controles y créditos actuales, y `UI-UX-BananaMusicController/UIWindows/` permanece intacto.
