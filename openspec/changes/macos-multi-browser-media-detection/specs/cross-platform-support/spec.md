## MODIFIED Requirements

### Requirement: Global media detection and playback control on macOS and Windows
The system SHALL detect currently playing media metadata (title, artist, status, source application, artwork, position, and duration) and support playback control commands (`media_play_pause`, `media_next`, `media_previous`, `media_seek`) natively on both macOS and Windows. On macOS, the system MUST detect active audio playback across native players (**Spotify**, **Apple Music**) and major web browsers (**Google Chrome**, **Safari**, **Microsoft Edge**, **Brave**, **Arc**, **Firefox**, **Opera**, **Vivaldi**, and **Zen Browser**) without requiring manual browser developer settings and without idle browser tabs shadowing a browser that is actively playing audio.

#### Scenario: Active playback displays synchronized metadata
- **WHEN** the user plays media in a supported player on macOS (Spotify, Apple Music, Google Chrome, Safari, Microsoft Edge, Brave, Arc, Firefox, Opera, Vivaldi, Zen Browser) or Windows (GSMTC sessions)
- **THEN** the widget displays the track title, artist, duration, progress, and artwork or source icon

#### Scenario: Playback controls command the active player
- **WHEN** the user clicks Play/Pause, Next, Previous, or seeks on the progress bar
- **THEN** the corresponding command is dispatched to the active media source (falling back to native macOS media commands when browser JavaScript automation is disabled or unavailable) and the widget updates its state

#### Scenario: Google Chrome playback is detected even when Safari is open and idle
- **WHEN** Safari is open on a regular webpage without audio and the user plays audio or video in Google Chrome on macOS
- **THEN** the widget detects Google Chrome as the active `Playing` source, displays the tab's cleaned title, artist/platform, and thumbnail or browser icon, and does NOT get shadowed by Safari

#### Scenario: Any website with audio is detected in supported macOS browsers
- **WHEN** the user plays audio or video on any website (such as YouTube, YouTube Music, Spotify Web, Apple Music Web, Netflix, Twitch, SoundCloud, Kick, Udemy, or a web radio) in Google Chrome, Brave, Arc, Microsoft Edge, Opera, Vivaldi, Safari, Firefox, or Zen Browser on macOS
- **THEN** the widget detects the active playback and displays the media metadata with `Playing` status even if JavaScript from Apple Events is disabled in the browser

#### Scenario: Native player priority over browsers is preserved
- **WHEN** Spotify or Apple Music is actively playing at the same time as a web browser on macOS
- **THEN** the system preserves the strict priority hierarchy (**Spotify > Apple Music > Browsers > Others**) and displays the highest-priority active player

#### Scenario: Idle browsers without audio do not trigger false playback state
- **WHEN** one or more supported browsers are open on macOS without any active audio output or active media session
- **THEN** the widget does NOT falsely report `Playing` status and keeps the audio visualizer idle

#### Scenario: Windows target preserves existing functionality
- **WHEN** the project is compiled and executed on Windows (`target_os = "windows"`)
- **THEN** GSMTC multi-session detection, playback controls, WASAPI Loopback, and the IPC event contract operate without regressions
