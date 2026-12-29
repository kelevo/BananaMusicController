## Context

Ver `proposal.md` (sección *Why*) para la motivación y las cuatro causas raíz identificadas en `src-tauri/src/media_controller_macos.rs`.

Restricciones clave de macOS (12.0+ hasta macOS 26/27):
- Los navegadores Chromium (`Google Chrome`, `Brave Browser`, `Arc`, `Microsoft Edge`, `Opera`, `Vivaldi`, `Chromium`) deshabilitan por defecto *"Allow JavaScript from Apple Events"*; cualquier script que dependa únicamente de `execute javascript` falla silenciosamente en instalaciones estándar.
- Firefox y Zen Browser (familia Gecko) no exponen diccionario AppleScript de pestañas/URLs.
- A partir de macOS 15.4 / 26+, el framework privado `MediaRemote.framework` restringe la lectura directa de *Now Playing* para binarios sin entitlements privados de Apple.
- En macOS 14.2+, CoreAudio expone de forma pública `kAudioHardwarePropertyProcessObjectList`, `kAudioProcessPropertyIsRunningOutput` y `kAudioProcessPropertyBundleID` / `kAudioProcessPropertyPID`, permitiendo consultar en microsegundos qué procesos/bundle IDs están emitiendo audio real sin permisos adicionales ni APIs privadas.

## Goals / Non-Goals

**Goals:**
- Detectar de forma instantánea y sin falsos positivos qué navegador está emitiendo audio real en macOS.
- Soportar los navegadores más populares en macOS mediante una tabla declarativa extensible: **Google Chrome** (+ Canary), **Safari**, **Brave**, **Arc**, **Microsoft Edge**, **Firefox**, **Opera** (+ Opera GX), **Vivaldi**, **Zen Browser** y **Chromium**.
- Eliminar el bloqueo por pestañas inactivas de Safari y la lista blanca restrictiva de 8 dominios en Chrome/Edge.
- Garantizar que Play/Pause, Siguiente y Anterior funcionen tanto en Apple Music y Safari (corrigiendo bugs actuales de enrutamiento) como en todos los navegadores incluso con *JavaScript from Apple Events* desactivado.
- Mantener 0 cambios de comportamiento en Windows (`#[cfg(target_os = "macos")]`).

**Non-Goals:**
- No depender de extensiones de navegador ni servidores locales WebSocket para capturar metadatos.
- No exigir al usuario habilitar manualmente *"Allow JavaScript from Apple Events"* ni desactivar SIP.
- No modificar la lógica de WinRT GSMTC ni la UI de Windows.

## Decisions

### 1. Detección de salida de audio por proceso mediante CoreAudio (macOS 14.2+) con fallback seguro (macOS 12–14.1)
- **Decisión:** Implementar en `src-tauri/src/media_controller_macos.rs` una consulta ligera FFI a `CoreAudio.framework` que obtiene el conjunto de `bundle_id` y `pid` con `kAudioProcessPropertyIsRunningOutput == 1`.
- **Cómo se integra con cada navegador:**
  - Si un navegador figura en el conjunto de procesos con audio activo, sabemos con certeza que está en estado `Playing` (incluso si `execute javascript` está deshabilitado o el sitio web no está en la lista de dominios conocidos).
  - Si un navegador NO está emitiendo audio, **nunca** puede usar el fallback genérico de "pestaña activa = Playing". Solo puede aparecer como `Paused` si un script JS autorizado confirma explícitamente un `<video>`/`<audio>` pausado, o si fue el último navegador activo recientemente pausado (cache breve para mantener el widget visible y permitir reanudar con Play).
- **Alternativas consideradas:**
  - *Usar `MediaRemote.framework` privado:* Descartado como fuente principal porque macOS 15.4+ y macOS 26/27 bloquean las lecturas de `MRMediaRemoteGetNowPlayingInfo` a apps sin entitlement privado.
  - *Exigir "Allow JavaScript from Apple Events":* Descartado por pésima UX (la mayoría de usuarios no activará esa opción en el menú de desarrollador).

### 2. Adaptador unificado basado en tabla para navegadores Chromium + soporte Gecko (Firefox/Zen)
- **Decisión:** Reemplazar las funciones duplicadas `fetch_from_chrome` y `fetch_from_edge` por una tabla declarativa `BROWSER_REGISTRY` con metadatos por navegador:
  - `id` (ej. `"chrome"`, `"brave"`, `"arc"`, `"edge"`, `"opera"`, `"vivaldi"`, `"safari"`, `"firefox"`, `"zen"`)
  - `app_name` para AppleScript (ej. `"Google Chrome"`, `"Brave Browser"`, `"Arc"`, `"Microsoft Edge"`, `"Opera"`, `"Vivaldi"`)
  - `bundle_ids` (incluyendo variantes como `com.google.Chrome`, `com.google.Chrome.canary`, `com.brave.Browser`, `company.thebrowser.Browser`, `com.microsoft.edgemac`, `com.operasoftware.Opera`, `com.operasoftware.OperaGX`, `com.vivaldi.Vivaldi`, `org.mozilla.firefox`, `app.zen-browser.zen`, `com.apple.Safari`)
  - `engine` (`Chromium`, `Safari`, `Gecko`)
  - `source_app` (`MediaSourceApp`), `display_name` y `accent_color`
- **Resolución de pestaña en Chromium / Safari:**
  1. Si JS por Apple Events responde, usar la pestaña con `video/audio` activo (o pausado) con `currentTime` y `duration` exactos.
  2. Si JS falla o no encuentra elemento pero CoreAudio confirma que el navegador está emitiendo audio:
     - Primero buscar una pestaña abierta con URL de plataforma multimedia conocida (lista ampliada: YouTube, YouTube Music, Spotify Web, Apple Music Web, SoundCloud, Twitch, Kick, Netflix, Disney+, Prime Video, Max, Vimeo, Udemy, Coursera, Platzi, Deezer, Tidal, Bandcamp, Mixcloud, Podcasts, etc.), priorizando la pestaña activa si coincide.
     - Si ninguna coincide con la lista ampliada (ej. radio web, red social, curso propio), tomar la **pestaña activa de la ventana frontal** del navegador que está emitiendo audio.
- **Resolución en Gecko (Firefox / Zen Browser):**
  - Cuando CoreAudio confirma salida de audio de `org.mozilla.firefox` o `app.zen-browser.zen`, leer el título de la ventana principal del PID mediante `CGWindowListCopyWindowInfo` (CoreGraphics) o AppleScript `System Events`, limpiar el sufijo del navegador (`— Mozilla Firefox`, `- Zen Browser`) y emitir `MediaState` con `status: Playing`.
- **Alternativa considerada:** Mantener funciones separadas por navegador → descartado por duplicación de cientos de líneas de AppleScript y alto costo de mantenimiento.

### 3. Comprobación segura de procesos en ejecución (sin truncamiento de 15 caracteres)
- **Decisión:** Complementar `pgrep` evitando la limitación de 15 caracteres de `p_comm` en macOS (ej. usar `pgrep -f "/<App>.app/Contents/MacOS/"` o comprobar por `bundle_id` / `pgrep -x` solo para nombres cortos), garantizando que apps como `"Google Chrome Canary"` o `"Microsoft Edge"` nunca fallen en la detección de proceso activo y jamás se auto-abran apps cerradas.

### 4. Control de reproducción con fallback nativo de teclas multimedia macOS + corrección de enrutamiento
- **Decisión:**
  1. Corregir `send_play_pause_macos`, `send_next_macos`, `send_previous_macos` y `send_seek_macos` para enrutar correctamente `MediaSourceApp::AppleMusic` (antes buscaba erróneamente `MediaSourceApp::MediaPlayer`) y `MediaSourceApp::Safari`.
  2. Para navegadores Chromium y Safari, intentar primero el control por JS (devolviendo `"OK"` si tuvo éxito real); si falla (por JS deshabilitado) o el navegador es Gecko (Firefox/Zen), despachar el evento nativo de tecla multimedia macOS (`NX_KEYTYPE_PLAY = 16`, `NX_KEYTYPE_NEXT = 17`, `NX_KEYTYPE_PREVIOUS = 18`) mediante `NSEvent` / `CGEvent` (`IOHIDPostEvent` / `NSEventTypeSystemDefined`), que macOS dirige directamente a la sesión multimedia activa del navegador.
- **Alternativa considerada:** Enviar atajos de teclado simulados (`space`, `k`) activando la ventana del navegador → descartado porque robaría el foco al usuario y rompería la experiencia de widget flotante.

### 5. Identidad visual en frontend (`MediaSourceApp`)
- **Decisión:** Mantener los valores existentes de `MediaSourceApp` y añadir variantes limpias para los navegadores populares (`Brave`, `Arc`, `Edge`, `Firefox`, `Opera`, `Vivaldi`) con iconos SVG vectoriales limpios y paletas de 4 colores en `ArtworkSection.tsx` y `colorExtractor.ts`. Si la pestaña reproduce un video de YouTube/Spotify Web/SoundCloud con miniatura descargable, sigue mostrando la carátula HD como siempre.

## Risks / Trade-offs

- **[Permiso de Automatización (Apple Events) en macOS para nuevos navegadores]** → La primera vez que la app consulte pestañas de un navegador recién soportado (ej. Brave o Arc), macOS puede mostrar el diálogo estándar de permiso de Automatización. Mitigación: consultar únicamente navegadores que estén en ejecución Y (preferiblemente) emitiendo audio o ya activos; si el usuario deniega el permiso AppleScript, hacer fallback silencioso al título de ventana (`CGWindowListCopyWindowInfo`) + CoreAudio para que el widget siga mostrando al menos el navegador activo sin errores.
- **[Compatibilidad con macOS 12–14.1 donde `kAudioHardwarePropertyProcessObjectList` no existe]** → Mitigación: si la consulta CoreAudio devuelve error (`OSStatus != 0`) o lista vacía en versiones antiguas de macOS, degradar limpiamente al modo heurístico por pestañas multimedia conocidas + JS (sin el fallback ciego de Safari que causaba el bloqueo).
- **[Control de `seek` sin JS en navegadores]** → Las teclas multimedia nativas de macOS soportan Play/Pause, Next y Previous, pero no `seek` arbitrario a un segundo exacto. Mitigación: `seek` sigue funcionando vía JS cuando está habilitado y falla de forma segura (no-op) cuando JS está bloqueado.
- **[Múltiples pestañas abiertas en Chrome mientras suena una pestaña en segundo plano sin JS]** → Si el usuario tiene YouTube sonando en una pestaña en segundo plano y está leyendo otra pestaña estática, la búsqueda priorizada de dominios multimedia encuentra la pestaña de YouTube antes de caer al fallback de la pestaña activa.
