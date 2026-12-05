# Spec Delta

## Purpose

Despachar de forma confiable las acciones de control multimedia (Play/Pause, Siguiente, Anterior y Seek) en Windows directamente contra la sesión WinRT GSMTC activa y prioritaria, evitando fallos por pérdida de foco de teclado o teclas multimedia ignoradas.

## ADDED Requirements

### Requirement: Direct GSMTC session dispatch for Windows playback actions
When the user triggers `media_play_pause`, `media_next`, `media_previous`, or `media_seek` on Windows, the backend SHALL resolve the highest-priority active session using the same priority order as metadata polling (Spotify > Apple Music > Browsers > Others) and invoke the native GSMTC transport control method on that session.

#### Scenario: Play/Pause toggles the active player reliably
- **WHEN** the user clicks the Play/Pause button on Windows while Spotify or a browser media session is active
- **THEN** the backend invokes the GSMTC play/pause toggle on that prioritized session and the player pauses or resumes immediately even though the widget window received the click focus

#### Scenario: Next and Previous track actions target the displayed session
- **WHEN** the user clicks Next or Previous while multiple media sessions exist on Windows
- **THEN** the backend skips forward or backward on the exact prioritized session currently displayed in the widget

#### Scenario: Seek targets the prioritized session
- **WHEN** the user drags and releases the progress bar in floating mode on Windows
- **THEN** the backend seeks playback position on the prioritized session rather than an arbitrary system current session

### Requirement: Media key fallback when GSMTC rejects a command
If no GSMTC session is available or a session rejects a native transport command on Windows, the backend MUST fall back to a properly flagged hardware media key event (`KEYEVENTF_EXTENDEDKEY`) without crashing or blocking the UI thread.

#### Scenario: Player without full GSMTC transport support
- **WHEN** the active Windows media source does not accept a direct GSMTC toggle or skip command
- **THEN** the backend dispatches a fallback extended media key input and refreshes media state without returning an unhandled error
