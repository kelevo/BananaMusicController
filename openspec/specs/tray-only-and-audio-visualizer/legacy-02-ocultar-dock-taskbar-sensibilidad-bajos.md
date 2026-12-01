# SPEC 02 — Ocultar de Dock/Taskbar y aumento de sensibilidad de bajos

> **Status:** Approved
> **Branch:** feat/tray-only-and-bass-tuning
> **Date:** 2026-11-24
> **Depends on:** SPEC 01
> **Objective:** Ocultar el widget del Dock en macOS y de la barra de tareas en Windows, aumentando la sensibilidad del visualizador de bajos.

---

## 1. Por qué existe esta especificación

Banana Music Controller fue diseñado como un widget flotante siempre visible y minimalista. Actualmente, en macOS la aplicación muestra un icono en el Dock (comportamiento de aplicación estándar de ventana completa) y en Windows puede llegar a desplegarse en la barra de tareas durante eventos de foco o interacción. Adicionalmente, el usuario requiere que las ondas reactivas al sonido tengan una respuesta visual ultra-reactiva (nivel B, ~x2 de ganancia y amplitud), de manera que los golpes de bombo y líneas de bajo se sientan prominentes e inmediatos incluso a volúmenes moderados.

---

## 2. Alcance (Scope)

**In:**

- Ocultar la aplicación del Dock de macOS configurando la política accesoria (`ActivationPolicy::Accessory`) en tiempo de ejecución en Tauri y `LSUIElement = true` en el empaquetado.
- Preservar la visibilidad y funcionalidad completa de la barra de menús superior (Menu Bar / Tray) y de la ventana flotante en macOS.
- Forzar la exclusión permanente de la barra de tareas en Windows mediante los estilos nativos de ventana extendida Win32 (`WS_EX_TOOLWINDOW` activo y remoción de `WS_EX_APPWINDOW`) sobre el `HWND`.
- Duplicar la sensibilidad y ganancia de captura de bajas frecuencias (20-150 Hz) en el backend de Rust ([audio_visualizer.rs](file:///Users/patrick/Desktop/code_projects/tauri-rust/Banana-Music-Controller/src-tauri/src/audio_visualizer.rs)) tanto para CoreAudio (macOS) como para WASAPI (Windows).
- Escalar los multiplicadores de amplitud de las 3 capas del espectro concéntrico en el frontend React ([AudioWaveSpectrum.tsx](file:///Users/patrick/Desktop/code_projects/tauri-rust/Banana-Music-Controller/src/components/AudioWaveSpectrum.tsx)) para una respuesta visual ultra-enérgica (~2x).

**Out of scope (para futuras especificaciones):**

- Sliders interactivos de configuración de ganancia por parte del usuario final en la interfaz gráfica.
- Modificación del tamaño base de la carátula o de la ventana del widget.
- Modificación de la extracción de frecuencias medias o agudas.

---

## 3. Modelo de datos (Data model)

Esta especificación no altera las firmas de eventos IPC existentes. Se reutiliza la estructura `AudioBands`:

```rust
// Bandas de audio emitidas a ~35 Hz hacia el frontend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioBands {
    pub bass: f32,    // 0.0 a 1.0 (escalado con ganancia 2x y curva ultra-reactiva)
    pub mid: f32,     // 0.0 a 1.0
    pub treble: f32,  // 0.0 a 1.0
}
```

En el frontend ([AudioWaveSpectrum.tsx](file:///Users/patrick/Desktop/code_projects/tauri-rust/Banana-Music-Controller/src/components/AudioWaveSpectrum.tsx)), los factores de deformación por capa se reajustan de la siguiente forma:

```typescript
// Amplitud ultra-reactiva escalada (~2x)
const waveAmp1 = (3.5 * subtleBreath + 32.0 * bass) * currentAmp; // Capa Exterior
const waveAmp2 = (2.2 * subtleBreath + 20.0 * bass) * currentAmp; // Capa Intermedia
const waveAmp3 = (1.0 * subtleBreath + 10.5 * bass) * currentAmp; // Capa Interior
```

---

## 4. Plan de implementación

1. **Configuración de política accesoria para macOS en `src-tauri/src/lib.rs`:**
   - En el bloque `.setup()` de Tauri, invocar condicionalmente `app.set_activation_policy(tauri::ActivationPolicy::Accessory)` bajo `#[cfg(target_os = "macos")]`.
   - Verificar que el icono del Dock no se muestre al iniciar la aplicación mientras el icono de la bandeja de menú y la ventana flotante continúan operando normalmente.

2. **Empaquetado sin presencia en Dock en `src-tauri/tauri.conf.json`:**
   - Añadir la propiedad `bundle > macOS > infoPlist` con `"LSUIElement": "1"` para asegurar que la versión empaquetada (`.app` / `.dmg`) no parpadee en el Dock al ser lanzada por el sistema.

3. **Refuerzo de exclusión de barra de tareas en Windows en `src-tauri/src/window_manager.rs`:**
   - Implementar función auxiliar `apply_toolwindow_style(window: &Window)` en Windows:
     - Consultar el `HWND` de la ventana.
     - Obtener estilos extendidos con `GetWindowLongW(hwnd, GWL_EXSTYLE)`.
     - Activar `WS_EX_TOOLWINDOW` (0x00000080) y desactivar `WS_EX_APPWINDOW` (0x00040000) mediante `SetWindowLongW`.
   - Invocar esta función en el setup inicial y tras cada evento de restauración o toggle de ventana.

4. **Aumento de sensibilidad de bajos en el backend (`src-tauri/src/audio_visualizer.rs`):**
   - En Windows (WASAPI Loopback):
     - Aumentar el multiplicador de cálculo RMS de bajos de `5.4` a `9.5`.
     - Ajustar la curva de ataque/pegada reduciendo el umbral de silencio a `0.008` y elevando el factor lineal.
   - En macOS (CoreAudio / cpal):
     - Aumentar el multiplicador de cálculo RMS de bajos de `7.5` a `14.0`.
     - Ajustar el factor de suavizado rápido para golpes de bombo instantáneos.

5. **Ampliación de amplitudes de onda en el frontend (`src/components/AudioWaveSpectrum.tsx`):**
   - Actualizar los multiplicadores de deformación de `waveAmp1`, `waveAmp2` y `waveAmp3`.
   - Ajustar el radio de resplandor `shadowBlur` para que la iluminación exterior acompañe la expansión de la onda sin perder nitidez.

6. **Verificación y validación de compilación:**
   - Ejecutar `npm run dev:all` y comprobar el comportamiento del Dock, la barra de tareas y la reactividad del espectro con pistas musicales de prueba.

---

## 5. Criterios de aceptación

- [ ] En macOS, la aplicación **no** muestra ningún icono en el Dock.
- [ ] En macOS, la aplicación **no** aparece en el selector de aplicaciones (`Cmd + Tab`).
- [ ] En macOS, el icono de la barra de menús superior (Menu Bar) y la ventana flotante funcionan al 100%.
- [ ] En Windows, la aplicación **no** muestra ningún botón en la barra de tareas al iniciar, al hacer clic sobre ella o al alternar su visibilidad.
- [ ] En Windows, el icono en el área de notificación (System Tray junto al reloj) muestra el menú contextual y controla la ventana normalmente.
- [ ] Al reproducir una canción con bombo o bajo marcado, las ondas concéntricas se expanden de forma visiblemente más enérgica e instantánea (nivel ultra-reactivo).
- [ ] Al pausar la música, las ondas se repliegan suavemente a su estado de reposo sin saltos bruscos.

---

## 6. Decisiones técnicas

- **Sí:** `ActivationPolicy::Accessory` en runtime + `LSUIElement` en `Info.plist`.
  *Razón:* Es el estándar oficial de Apple para widgets flotantes y utilidades de barra de menú sin presencia en el Dock.
- **Sí:** Aplicación de `WS_EX_TOOLWINDOW` vía Win32 API en Windows.
  *Razón:* Garantiza a bajo nivel que Windows nunca asigne un botón en la barra de tareas a la ventana principal, independientemente de llamadas a `set_focus()` o `show()`.
- **Sí:** Aumento de ganancia combinado en backend (Rust) y frontend (Canvas React).
  *Razón:* Permite que el backend capture transitorios sutiles de frecuencias bajas mientras el canvas renderiza una expansión física amplia y definida sin saturar el procesamiento matemático.

---

## 7. Riesgos identificados

| Riesgo | Mitigación |
|---|---|
| En macOS, una app con `Accessory` puede perder foco fácilmente | La ventana principal tiene configurado `alwaysOnTop: true`, garantizando que permanezca visible sobre otras aplicaciones. |
| Saturación visual del canvas si el volumen de la música es muy alto | Se mantiene la función `Math.min(1.0, ...)` y delimitadores de radio máximo en `drawSmoothSpline` para evitar que la onda se recorte en los bordes del canvas. |

---

## 8. Lo que no está en esta especificación

- Controles deslizantes de ecualización o ajuste manual de ganancia en la UI.
- Modificación del tamaño general de la píldora flotante.
- Compatibilidad con Linux.
