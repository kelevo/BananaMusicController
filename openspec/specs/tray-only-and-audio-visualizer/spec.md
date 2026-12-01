# Tray-Only Mode & Audio Visualizer Bass Sensitivity

## Purpose

Ocultar Banana Music Controller del Dock de macOS y de la barra de tareas de Windows para que opere estrictamente como un widget flotante gestionado desde la barra de menús / System Tray, y aumentar la sensibilidad del visualizador de espectro reactivo a bajas frecuencias (~2x) para golpes de bombo inmediatos y enérgicos.

> **Referencia histórica:** Migrado desde `specs/02-ocultar-dock-taskbar-sensibilidad-bajos.md` (respaldo íntegro conservado en `legacy-02-ocultar-dock-taskbar-sensibilidad-bajos.md`).

## Requirements

### Requirement: macOS Dock exclusion via Accessory activation policy
The application SHALL hide its icon from the macOS Dock and application switcher (`Cmd + Tab`) by applying `ActivationPolicy::Accessory` at runtime and setting `LSUIElement` in `Info.plist` for packaged builds, while preserving the Menu Bar tray icon and floating window.

#### Scenario: App launches on macOS without Dock presence
- **WHEN** Banana Music Controller starts on macOS (both in development and as a bundled `.app`/`.dmg`)
- **THEN** no icon appears in the Dock or `Cmd + Tab` switcher, while the Menu Bar icon and Always-on-Top widget remain fully functional

### Requirement: Windows Taskbar exclusion via WS_EX_TOOLWINDOW
The application SHALL exclude its main window from the Windows Taskbar by enabling `WS_EX_TOOLWINDOW` and removing `WS_EX_APPWINDOW` on the native `HWND` during initialization and upon visibility/focus restore events.

#### Scenario: App runs and toggles visibility on Windows without Taskbar button
- **WHEN** the user starts, focuses, hides, or shows the widget on Windows
- **THEN** no button appears in the Windows Taskbar and the widget remains controllable exclusively via the System Tray icon and floating UI

### Requirement: High-sensitivity low-frequency bass capture in backend
The audio visualizer backend SHALL apply heightened low-frequency (20–150 Hz) RMS gain multipliers and responsive attack curves on both macOS (CoreAudio / cpal) and Windows (WASAPI Loopback), emitting normalized `AudioBands` (`0.0` to `1.0`) at ~35 Hz without saturating past `1.0`.

#### Scenario: Bass-heavy track drives high bass band values
- **WHEN** audio with prominent kick drums or bass lines plays even at moderate volume
- **THEN** the backend emits responsive `AudioBands.bass` values clamped safely within `0.0..=1.0`

### Requirement: Ultra-reactive 3-layer concentric wave spectrum in frontend
The frontend `AudioWaveSpectrum` component SHALL render 3 concentric wave layers driven by the real-time `bass` band with amplified deformation factors and smooth decay back to idle state when playback pauses.

#### Scenario: Waves expand energetically on bass hits
- **WHEN** playback is active and `AudioBands.bass` spikes
- **THEN** the outer, middle, and inner wave layers expand smoothly and energetically within canvas bounds

#### Scenario: Waves settle smoothly when paused
- **WHEN** playback is paused or stopped
- **THEN** the wave layers smoothly contract to their idle resting state without abrupt visual jumps
