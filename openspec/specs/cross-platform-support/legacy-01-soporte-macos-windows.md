# SPEC 01 — Soporte multiplataforma para macOS y Windows

> **Status:** Approve
> **Branch:** feat/cross-platform-macos-support
> **Date:** 2026-11-20
> **Depends on:** Ninguna
> **Objective:** Adaptar la arquitectura de Banana Music Controller para compilar y operar nativamente tanto en macOS como en Windows con total paridad funcional.

---

## 1. Por qué existe esta especificación

Banana Music Controller fue diseñado inicialmente con APIs específicas y exclusivas de Windows (WinRT GSMTC, WASAPI Loopback, Win32 User32 APIs y WebView2). Para permitir su ejecución y compilación en macOS, es necesario desacoplar la capa de bajo nivel en adaptadores específicos por sistema operativo (`cfg(target_os = "windows")` y `cfg(target_os = "macos")`), manteniendo intacto el contrato de eventos e interfaz con el frontend React.

---

## 2. Alcance (Scope)

**In:**

- Detección y control multimedia global en macOS mediante enlace dinámico con `MediaRemote.framework` (título, artista, estado de reproducción, duración, progreso y carátula).
- Captura de audio de sistema en macOS 12.3+ mediante `ScreenCaptureKit` (modo exclusivo de audio) con análisis FFT para el visualizador reactivo de ondas.
- Fallback seguro para el visualizador en macOS en caso de falta de permisos de grabación del sistema o versiones previas de SO (mantener la interfaz estable sin bloqueos).
- Ajuste de ventana y snap a la esquina (`snap_to_bottom_right`) adaptado a macOS respetando el Dock y la barra de menús superior.
- Aislamiento condicional de flags de WebView2 en Windows (`cfg(target_os = "windows")`).
- Configuración de empaquetado multiplataforma en `tauri.conf.json` para soportar `.dmg` y `.app` en macOS y `.exe` (NSIS) en Windows.
- Compatibilidad del script `clean:port` en `package.json` para entornos Unix (macOS) y Windows.

**Out of scope (para futuras especificaciones):**

- Soporte para distribuciones Linux (ej. MPRIS / PulseAudio / PipeWire).
- Publicación o firma para la Mac App Store (se mantiene distribución independiente sin sandbox de App Store por el uso de `MediaRemote`).
- Soporte de captura de audio en macOS < 12.3 mediante drivers de terceros (como BlackHole o Loopback).

---

## 3. Modelo de datos (Data model)

No se introducen cambios que rompan el contrato existente de eventos IPC entre Tauri y el frontend React. Se reutilizan las mismas estructuras JSON camelCase enviadas mediante `app.emit("media-state-changed")` y `app.emit("audio-spectrum-bands")`:

```rust
// Estado multimedia enviado al frontend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub status: PlaybackStatus,      // Playing | Paused | Stopped | Closed
    pub source_app: MediaSourceApp,  // Spotify | Chrome | YouTube | Udemy | MediaPlayer | Unknown
    pub thumbnail_base64: Option<String>,
    pub accent_color: String,
    pub position_seconds: u32,
    pub duration_seconds: u32,
}

// Bandas de frecuencias para el visualizador reactivo
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioBands {
    pub bass: f32,    // 0.0 a 1.0
    pub mid: f32,     // 0.0 a 1.0
    pub treble: f32,  // 0.0 a 1.0
}
```

---

## 4. Plan de implementación

1. **Configuración de dependencias y empaquetado base:**
   - Modificar `src-tauri/Cargo.toml` para definir dependencias exclusivas bajo `[target.'cfg(target_os = "macos")'.dependencies]` (`objc2`, `block2` o enlace FFI a frameworks nativos de macOS).
   - Actualizar `src-tauri/tauri.conf.json` para definir targets de bundle condicionales (`dmg`, `app`, `nsis`).
   - Crear un script Node multiplataforma `scripts/clean-port.js` y actualizar `package.json` para reemplazar la invocación fija de PowerShell.

2. **Aislamiento en `src-tauri/src/lib.rs`:**
   - Envolver la variable de entorno `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` dentro de `#[cfg(target_os = "windows")]`.
   - Garantizar que la inicialización del System Tray funcione de forma idéntica en macOS y Windows.

3. **Adaptador de posicionamiento y Snap (`window_manager.rs`):**
   - Refactorizar `snap_to_bottom_right` usando compilación condicional: mantener la lógica Win32 en Windows y utilizar las APIs de monitores de Tauri / Cocoa en macOS para calcular el área de trabajo descontando la altura de la barra de menú superior y el Dock.

4. **Adaptador multimedia para macOS (`media_controller.rs`):**
   - Crear módulo específico de macOS para consultar `MRMediaRemoteGetNowPlayingInfo` y registrar notificaciones de cambio `kMRMediaRemoteNowPlayingInfoDidChangeNotification`.
   - Mapear la información recuperada de `MediaRemote` a la estructura `MediaState` y convertir la imagen de carátula a Base64.
   - Implementar comandos de control (`media_play_pause`, `media_next`, `media_previous`, `media_seek`) mediante `MRMediaRemoteSendCommand`.

5. **Adaptador de captura de audio para macOS (`audio_visualizer.rs`):**
   - Implementar la captura en un hilo dedicado usando `ScreenCaptureKit` (`SCStreamConfiguration` configurado con `capturesAudio = true` y sin capturar video).
   - Conectar el callback de audio PCM al algoritmo de ventana FFT existente para emitir `AudioBands`.
   - Incorporar comprobación de permisos TCC: si no hay permisos de grabación de audio de sistema o la versión de macOS es menor a 12.3, registrar advertencia en log y emitir bandas en reposo (0.0) sin bloquear la app.

6. **Verificación de compilación cruzada:**
   - Ejecutar `cargo check` y compilar el backend en macOS asegurando que el build de Rust finalice sin advertencias ni errores.

---

## 5. Criterios de aceptación

- [ ] El proyecto compila sin errores en macOS mediante `npm run tauri dev`.
- [ ] El script `npm run clean:port` se ejecuta correctamente tanto en macOS como en Windows sin arrojar errores de comando no encontrado.
- [ ] Al reproducir música en cualquier aplicación compatible en macOS (Spotify, Apple Music, YouTube en Safari/Chrome), el widget muestra título, artista, duración y carátula.
- [ ] Los botones de Play/Pause, Siguiente, Anterior y la barra de progreso controlan la reproducción en macOS.
- [ ] El comando de snap y doble clic posiciona la ventana en la esquina inferior derecha respetando la barra de menú y el Dock de macOS.
- [ ] En macOS 12.3+ con permisos de audio otorgados, las ondas del espectro reaccionan a los graves del sonido en tiempo real.
- [ ] En ausencia de permisos de audio en macOS, la aplicación funciona de forma estable sin crashear.
- [ ] La compilación en Windows (`target_os = "windows"`) permanece completamente intacta sin regresiones funcionales.

---

## 6. Decisiones técnicas

- **Sí:** Enlace dinámico con `MediaRemote.framework` en macOS.
  *Razón:* Es la única API nativa en macOS que otorga soporte universal para cualquier aplicación que emita multimedia en el sistema (Spotify, navegadores, Music, etc.), equiparando la experiencia de GSMTC en Windows.
- **No:** AppleScript exclusivo.
  *Razón:* Limitaría la app únicamente a Spotify y Apple Music, ignorando reproductores de navegadores (Chrome, YouTube) y aplicaciones de terceros.
- **Sí:** `ScreenCaptureKit` (audio-only) en macOS 12.3+.
  *Razón:* API oficial y acelerada por hardware de Apple para capturar audio loopback de sistema sin obligar al usuario a instalar extensiones de kernel o drivers de audio virtuales como BlackHole.
- **No:** Forzar drivers virtuales (BlackHole / Soundflower).
  *Razón:* Requiere instalación manual externa compleja por parte del usuario final y reinicio de configuración de salidas de audio.
- **Sí:** Script de limpieza de puertos en Node.js.
  *Razón:* Elimina la dependencia de PowerShell en sistemas basados en Unix como macOS.

---

## 7. Riesgos identificados

| Riesgo | Mitigación |
|---|---|
| Permiso de grabación de pantalla y audio denegado por el usuario en macOS | Manejo de error silencioso y fallback en `audio_visualizer.rs`: la app emite bandas en cero y continúa funcionando normalmente como controlador. |
| Incompatibilidad de `ScreenCaptureKit` en versiones de macOS anteriores a 12.3 | Verificación de versión del sistema en tiempo de ejecución (`#[cfg(target_os = "macos")]` con fallback seguro). |
| APIs privadas de `MediaRemote.framework` no disponibles en Mac App Store | La aplicación se distribuye fuera de la Mac App Store (DMG y GitHub Releases con licencia MIT de código abierto). |

---

## 8. Lo que no está en esta especificación

- Soporte para plataformas Linux.
- Modo de captura mediante micrófono físico (solo se contempla loopback de audio del sistema).
- Firma con certificado Apple Developer ID ni notarización automatizada (se contemplará en una especificación de CI/CD para releases).
