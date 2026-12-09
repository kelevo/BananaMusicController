# Spec Delta

## ADDED Requirements

### Requirement: Contrasting ambient glow behind embedded taskbar player content
In Windows embedded taskbar mode, the widget SHALL render a subtle, smooth ambient glow behind the circular artwork, track title, and artist using a contrasting color derived from the active track palette so the player looks cleanly integrated into the taskbar.

#### Scenario: Active track displays contrasting glow in taskbar
- **WHEN** media is displayed in Windows embedded taskbar mode
- **THEN** a soft contrasting glow SHALL illuminate behind the artwork, title, and artist without creating a hard opaque rectangular card border

### Requirement: Amplified audio wave animation inside Windows taskbar bounds
In Windows embedded taskbar mode, the audio wave spectrum behind the circular artwork SHALL boost its wave amplitude so audio reactivity remains clearly perceptible inside small and standard taskbars while remaining strictly clipped within the taskbar window boundaries.

#### Scenario: Audio waves are clearly visible while playing in taskbar mode
- **WHEN** music plays while the player is embedded in the Windows taskbar
- **THEN** the wave spectrum behind the circular artwork SHALL expand noticeably upward and laterally with the beat without overflowing outside the taskbar clip region

### Requirement: Embedded taskbar player stays visible when Windows shell flyouts open
In Windows embedded taskbar mode, the player window SHALL remain visible above the taskbar surface when the user opens Windows shell flyouts such as Quick Settings (brightness/Wi-Fi/volume), Notification Center, tray overflow, or the Start Menu, without stealing focus or dismissing those panels.

#### Scenario: Opening Quick Settings, Notification Center, or Start Menu
- **WHEN** the user opens Quick Settings, Notification Center, or the Start Menu on Windows 11 while the player is embedded in the taskbar
- **THEN** the embedded player SHALL stay visible on the taskbar instead of disappearing behind it
- **AND** the opened Windows panel SHALL remain open and interactive without losing focus
