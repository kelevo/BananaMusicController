## Context

El proyecto ya cuenta con la ventana de configuración (`SettingsWindow.tsx`), persistencia en `settings.json`, y el modo mini reproductor de macOS (`window_manager.rs`). Véase `proposal.md` para la motivación y los 9 puntos del rediseño visual exclusivo para macOS. Tu entorno de pruebas corre **macOS 27.2.1**, con soporte nativo para `NSGlassEffectView` (Liquid Glass).

## Goals / Non-Goals

**Goals:**
- Implementar el estilo **Liquid Glass** nativo de macOS (`NSGlassEffectView`) alternable en vivo con **Dark**, tanto en modo Normal como en modo Mini.
- Rediseñar la ventana de configuración de macOS al estilo minimalista `#0F0F0F` fiel a `ConfiguracionBananaMusicControllerMacOS.png`.
- Fijar la altura del mini reproductor de macOS en `52 px` (~10% menor que los ~58 px anteriores).
- Renovar los iconos de Apple Music, Safari, barra de menús, icono oficial de la app (`.icns` + PNGs), configuración del instalador DMG y banner del `README.md`.
- Limpiar únicamente `UI-UX-BananaMusicController/UIMacOS/` manteniendo intacto `UI-UX-BananaMusicController/UIWindows/` y las variantes negras.

**Non-Goals:**
- No generar el `.dmg` todavía (se probará primero en `npm run tauri dev`).
- No modificar la UI ni el comportamiento de Windows (solo ignorar `macos_style` en Windows).

## Decisions

### 1. Liquid Glass nativo en macOS con `window-vibrancy` (v0.8+)
- **Decisión:** Agregar `window-vibrancy` bajo `[target.'cfg(target_os = "macos")'.dependencies]` y activar `"macOSPrivateApi": true` en `tauri.conf.json`.
  - Cuando `macos_style == "liquidglass"`: invocar `apply_liquid_glass` con `NSGlassEffectViewStyle::Clear` (o `Regular`), `radius` coincidiendo con el radio de la píldora (`18.0` en Normal, `14.0` en Mini) e `interactive(true)`, con fallback automático a `apply_vibrancy(NSVisualEffectMaterial::HudWindow)` en macOS < 26.
  - Cuando `macos_style == "dark"`: invocar `clear_liquid_glass` / `clear_vibrancy` y restaurar el fondo oscuro sólido.
- **Alineación exacta ventana ↔ píldora:** Como `NSGlassEffectView` envuelve el `NSWindow` completo, en modo `Liquidglass` (y en modo Mini) eliminamos el padding transparente externo de `#root` y ajustamos el `LogicalSize` de la ventana a las dimensiones exactas de la píldora (`308×70` en Normal, `276×52` en Mini) para que el borde especular de vidrio coincida al píxel con la tarjeta, igual que en `MacOS.jpg`. Sobre el vidrio nativo se dibuja únicamente un degradado translúcido sutil (`rgba(accent, 0.28)` → `rgba(255,255,255,0.06)`) para preservar el tinte dinámico de la carátula.
- **Alternativa considerada:** Simular Liquid Glass solo con CSS `backdrop-filter: blur()`. Descartado porque en WebView sobre ventana transparente no reproduce la refracción ni el borde especular nativo de Apple (`NSGlassEffectView`) solicitado explícitamente por el usuario.

### 2. Reproductor Mini de altura fija (`52 px`)
- **Decisión:** Reemplazar la lectura de `defaults read com.apple.dock tilesize` en `window_manager.rs` por una constante `MACOS_MINI_HEIGHT: u32 = 52` (~10% menor que el valor previo ~58 px), con ancho `276 px` y carátula circular de `38 px` + espectro proporcional.

### 3. Persistencia y diseño de la Ventana de Configuración en macOS
- **Decisión:** Extender `AppSettings` con `macos_style: String` (`"dark"` por defecto, valores válidos `"dark" | "liquidglass"`) y exponer `macosStyle` en `EffectiveSettingsPayload`.
- En `SettingsWindow.tsx`, cuando `platform === "macos"`, renderizar el layout minimalista `#0F0F0F` (tamaño de ventana `420×380 px`):
  - `LogoCompletoBlanco.svg` centrado arriba.
  - Sección **Modo del reproductor**: cápsula con borde `1px solid rgba(255,255,255,0.22)` y botones `Reproductor normal` / `Reproductor mini` (activo: fondo `#FFFFFF`, texto `#0F0F0F`).
  - Sección **Estilo**: misma cápsula con `Dark` / `Liquidglass`.
  - Pie derecho: `LogoMinusOneKelevo.svg`.

### 4. Generación de Iconos Oficiales de macOS y Fondo del Instalador DMG
- **Iconos de app (`src-tauri/icons/`):** Rasterizar `IconoDockTareasBlanco.svg` a `1024×1024` (usando `rsvg-convert` / `qlmanage` / `sips` o `npx tauri icon`) para generar `icon.icns`, `icon.png`, `32x32.png`, `128x128.png`, `128x128@2x.png`, etc., preservando el formato oficial de macOS.
- **Icono barra de menús (`src-tauri/icons/tray.png` y `tray@2x.png`):** Rasterizar `IconoBarraMenusTareasBlanco.svg` a `22×22` y `44×44` PNG con transparencia limpia.
- **Fondo del Instalador DMG (`src-tauri/icons/dmg-background.png`):** Generar una imagen limpia `1200×800` (`@2x` para ventana `600×400`) con fondo `#0F0F0F`, el texto `"Arrastra a Banana Music Controller hacia tu carpeta de apps"` centrado arriba, la flecha blanca `←` al centro y el logo `KELEVO | ESTUDIO` abajo a la derecha — **sin** pintar la carpeta ni el icono de la app en el fondo para evitar duplicados con Finder. Configurar en `src-tauri/tauri.conf.json`:
  - `windowSize`: `{ "width": 600, "height": 400 }`
  - `applicationFolderPosition`: `{ "x": 150, "y": 200 }` (izquierda)
  - `appPosition`: `{ "x": 450, "y": 200 }` (derecha)

### 5. Organización y Limpieza de Assets
- `LogoCompletoBlanco.svg`, `LogoMinusOneKelevo.svg`, `Demostracion.svg` → `src/assets/branding/` (referenciando `src/assets/branding/Demostracion.svg` como banner principal en `README.md`).
- `IconoAppleMusic.png` → `src/assets/icons/icono_music.png`.
- `IconoSafari.png` → `src/assets/icons/icono_safari.png`.
- Eliminar únicamente `UI-UX-BananaMusicController/UIMacOS/` (conservando `UI-UX-BananaMusicController/UIWindows/` y los SVG negros).

## Risks / Trade-offs

- **[Versión exacta de API `window-vibrancy` con `NSGlassEffectView`]** → Según la versión publicada en crates.io, la firma de `apply_liquid_glass` puede variar o requerir un feature/versión específica. *Mitigación:* Verificar la versión exacta en crates.io al iniciar la implementación; si `window-vibrancy` aún no publica `apply_liquid_glass` en stable, usar el binding directo seguro vía `objc2` / `tauri-plugin-liquid-glass` manteniendo exactamente el mismo contrato externo.
- **[Recorte de la animación del espectro en modo Liquid Glass sin padding externo]** → Al ajustar el `NSWindow` exactamente a la píldora (`308×70` / `276×52`), la sombra/alas del espectro que sobresalían ligeramente del borde quedarán contenidas dentro del `border-radius` del cristal (coincidiendo exactamente con la referencia `MacOS.jpg`). *Mitigación:* Mantener el espectro bien proporcionado dentro de la altura de la píldora para que sea claramente visible dentro del cristal.
