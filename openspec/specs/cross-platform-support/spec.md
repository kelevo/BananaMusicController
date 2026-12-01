# Cross-Platform Support (macOS & Windows)

## Purpose

Adaptar la arquitectura de Banana Music Controller para compilar y operar nativamente tanto en macOS (12.0+) como en Windows (10/11) con paridad funcional completa, manteniendo un contrato IPC único entre el backend en Rust (Tauri v2) y el frontend en React 19 + TypeScript.

> **Referencia histórica:** Migrado desde `specs/01-soporte-macos-windows.md` (respaldo íntegro conservado en `legacy-01-soporte-macos-windows.md`).

## Requirements

### Requirement: Conditional OS backend isolation and unified IPC contract
The backend SHALL isolate operating-system-specific APIs behind `#[cfg(target_os = "macos")]` and `#[cfg(target_os = "windows")]` while emitting identical camelCase JSON payloads (`MediaState` and `AudioBands`) to the React frontend via `media-state-changed` and `audio-spectrum-bands`.

#### Scenario: Backend compiles cleanly on macOS without Windows dependencies
- **WHEN** the project is compiled on macOS via `cargo check` or `npm run tauri dev`
- **THEN** Windows-only flags such as `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` and WinRT/Win32 calls are excluded and compilation succeeds without errors

#### Scenario: Windows target preserves existing functionality
- **WHEN** the project is compiled and executed on Windows (`target_os = "windows"`)
- **THEN** GSMTC, WASAPI Loopback, Win32 APIs, and the IPC event contract operate without functional regressions

### Requirement: Global media detection and playback control on macOS and Windows
The system SHALL detect currently playing media metadata (title, artist, status, source application, artwork, position, and duration) and support playback control commands (`media_play_pause`, `media_next`, `media_previous`, `media_seek`) natively on both macOS and Windows.

#### Scenario: Active playback displays synchronized metadata
- **WHEN** the user plays media in a supported player on macOS (Spotify, Apple Music, Safari, Chrome, Edge) or Windows (GSMTC sessions)
- **THEN** the widget displays the track title, artist, duration, progress, and artwork or source icon

#### Scenario: Playback controls command the active player
- **WHEN** the user clicks Play/Pause, Next, Previous, or seeks on the progress bar
- **THEN** the corresponding command is dispatched to the active media source and the widget updates its state

### Requirement: System audio capture with graceful fallback
The system SHALL capture system audio in a dedicated background thread to compute low-frequency `AudioBands` for the reactive spectrum visualizer, and MUST fall back safely to idle/fallback behavior without crashing when permissions or OS capabilities are unavailable.

#### Scenario: Audio capture active with permissions granted
- **WHEN** system audio capture is available and permissions are granted on macOS or Windows
- **THEN** the backend emits `audio-spectrum-bands` events reflecting real-time bass energy

#### Scenario: Missing audio permissions on macOS
- **WHEN** system audio recording permissions are denied or unavailable on macOS
- **THEN** the application does not crash and continues operating normally as a media controller

### Requirement: Adaptive corner snap respecting OS work area
The `snap_to_bottom_right` command SHALL position the floating widget at the bottom-right corner of the active monitor while respecting the macOS Menu Bar and Dock, or the Windows Taskbar.

#### Scenario: Double-click snaps widget to bottom-right work area
- **WHEN** the user double-clicks the widget or selects the align action from the context menu
- **THEN** the window moves to the bottom-right corner without overlapping the macOS Dock/Menu Bar or the Windows Taskbar

### Requirement: Cross-platform packaging and development tooling
The project SHALL support cross-platform bundling (`.dmg`/`.app` on macOS and `.exe` NSIS on Windows) and provide a Node.js port-cleanup script (`scripts/clean-port.js`) that runs identically on Unix and Windows shells.

#### Scenario: Port cleanup runs on macOS and Windows
- **WHEN** the developer runs `npm run clean:port` on macOS or Windows
- **THEN** the script executes via Node.js without relying on OS-exclusive shell commands like PowerShell
