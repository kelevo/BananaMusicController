# Spec Delta

## MODIFIED Requirements

### Requirement: High-sensitivity low-frequency bass capture in backend
The audio visualizer backend SHALL apply adaptive low-frequency (20–150 Hz), mid, and treble RMS normalization on both macOS (CoreAudio / cpal) and Windows (WASAPI Loopback), emitting normalized `AudioBands` (`0.0` to `1.0`) continuously at ~35 Hz without saturating past `1.0` and without stalling on empty packets, low system volume, or device reconnections on Windows.

#### Scenario: Bass-heavy track drives high bass band values
- **WHEN** audio with prominent kick drums or bass lines plays even at moderate or low system volume
- **THEN** the backend emits responsive `AudioBands.bass` values clamped safely within `0.0..=1.0`

#### Scenario: Windows WASAPI loopback receives empty packets or reconnects during playback
- **WHEN** media playback is active (`Playing`) on Windows and WASAPI loopback temporarily returns zero packets, low-amplitude samples below the noise floor, or experiences an endpoint reconnection
- **THEN** the backend SHALL continue emitting `audio-bands-update` events at ~35 Hz using a smooth reactive fallback instead of stalling the animation

#### Scenario: Windows audio device uses 32-bit integer PCM or IEEE float mix format
- **WHEN** the Windows default audio endpoint reports a `WAVEFORMATEXTENSIBLE` mix format (32-bit IEEE float, 32-bit integer PCM, or 16-bit PCM)
- **THEN** the visualizer backend SHALL decode samples according to the actual format subtype without producing `NaN` or invalid band values

#### Scenario: Playback pauses on Windows with no audio packets
- **WHEN** media playback transitions to `Paused` or `Stopped` on Windows even when WASAPI returns zero packets
- **THEN** the backend SHALL emit decayed zeroed `AudioBands` so the wave spectrum contracts cleanly to rest
