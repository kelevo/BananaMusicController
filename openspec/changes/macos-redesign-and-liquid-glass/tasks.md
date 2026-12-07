## 1. Assets, Iconos Oficiales de macOS y Banner de README

- [x] 1.1 Mover `LogoCompletoBlanco.svg`, `LogoMinusOneKelevo.svg` y `Demostracion.svg` a `src/assets/branding/`, reemplazar `src/assets/icons/icono_music.png` con `IconoAppleMusic.png` y `src/assets/icons/icono_safari.png` con `IconoSafari.png`, verificando que los archivos existan en sus rutas destino.
- [x] 1.2 Generar `src-tauri/icons/tray.png` (22×22) y `src-tauri/icons/tray@2x.png` (44×44) desde `IconoBarraMenusTareasBlanco.svg`, y generar el set oficial de iconos de macOS (`icon.icns`, `icon.png`, `32x32.png`, `64x64.png`, `128x128.png`, `128x128@2x.png`) desde `IconoDockTareasBlanco.svg`, verificando sus dimensiones con `sips`.
- [x] 1.3 Generar la imagen de fondo limpia del instalador DMG (`src-tauri/icons/dmg-background.png`, 1200×800 `@2x`, fondo `#0F0F0F`, texto `"Arrastra a Banana Music Controller hacia tu carpeta de apps"` centrado, flecha `←` y logo `KELEVO | ESTUDIO` abajo a la derecha sin duplicar los iconos de Finder) y configurar `bundle.macOS.dmg` (`background`, `windowSize`, `applicationFolderPosition` izquierda, `appPosition` derecha) en `src-tauri/tauri.conf.json`, verificando la validez JSON del archivo.
- [x] 1.4 Actualizar `README.md` colocando `src/assets/branding/Demostracion.svg` como banner principal en la parte superior del documento y verificar que la ruta relativa resuelva correctamente.

## 2. Backend Rust: Estilo Liquid Glass, Altura Fija Mini y Configuración

- [x] 2.1 Extender `src-tauri/src/settings.rs` con el campo `macos_style` (`"dark"` | `"liquidglass"`, por defecto `"dark"`), sanitización, serialización camelCase y pruebas unitarias, verificadas con `cargo test --manifest-path src-tauri/Cargo.toml`.
- [x] 2.2 Activar `"macOSPrivateApi": true` en `src-tauri/tauri.conf.json`, añadir la dependencia nativa de Liquid Glass (`window-vibrancy` o binding `NSGlassEffectView` con fallback a `NSVisualEffectView`) bajo `[target.'cfg(target_os = "macos")'.dependencies]` en `src-tauri/Cargo.toml`, y verificar compilación con `cargo check --manifest-path src-tauri/Cargo.toml`.
- [x] 2.3 Actualizar `src-tauri/src/window_manager.rs` para: fijar la altura del mini reproductor de macOS en `52 px` (sin consultar el tamaño del Dock), aplicar/limpiar Liquid Glass nativo con `cornerRadius` exacto (`18.0` en Normal, `14.0` en Mini) según `macos_style`, ajustar las dimensiones de la ventana `main` en modo Liquid Glass (`308×70` en Normal, `276×52` en Mini) y ajustar las dimensiones de la ventana `settings` en macOS (`420×380`), verificando con `cargo check --manifest-path src-tauri/Cargo.toml`.

## 3. Frontend: Ventana de Configuración Minimalista y Estilo Liquid Glass

- [x] 3.1 Actualizar `src/types/settings.ts` con `macosStyle: "dark" | "liquidglass"` y rediseñar la vista de macOS en `src/components/SettingsWindow.tsx` y `src/styles/settings.css` fiel a `ConfiguracionBananaMusicControllerMacOS.png`: fondo `#0F0F0F`, `LogoCompletoBlanco.svg` arriba, selectores cápsula para **Modo del reproductor** (`Reproductor normal` | `Reproductor mini`) y **Estilo** (`Dark` | `Liquidglass`), y `LogoMinusOneKelevo.svg` en la esquina inferior derecha (manteniendo intacta la vista de Windows), verificando con `npm run build`.
- [x] 3.2 Actualizar `src/App.tsx`, `src/components/AudioWidget.tsx` y `src/styles/widget.css` para soportar la clase `is-liquid-glass` (eliminando padding externo de `#root` en modo Liquid Glass para alinear el borde especular nativo con la píldora, y aplicando tinte translúcido dinámico del color de la carátula) tanto en el reproductor normal como en el mini reproductor de `52 px`, verificando con `npm run build`.

## 4. Limpieza y Verificación Integral (Sin Generar DMG)

- [x] 4.1 Eliminar únicamente la carpeta `UI-UX-BananaMusicController/UIMacOS/` (conservando `UI-UX-BananaMusicController/UIWindows/` y las variantes negras intactas) y verificar con `ls` que no existan archivos huérfanos en `UIMacOS`.
- [x] 4.2 Ejecutar `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` y `cargo test --manifest-path src-tauri/Cargo.toml`, confirmando cero errores y todas las pruebas en verde, dejando el proyecto listo para pruebas en `npm run tauri dev` (sin generar `.dmg` todavía).
