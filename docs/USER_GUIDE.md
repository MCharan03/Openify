# PulseWave User Guide

## Getting Started

1. **Add Local Music**: Click **Add Music Folder** in the top-right header (or in **Settings**) and select a directory containing `.mp3`, `.flac`, `.wav`, `.ogg`, or `.aac` files. PulseWave indexes tracks, extracts embedded album art, and watches folders for additions or removals.
2. **Search Everything**: Use **Search** to query your local library (FTS5 Unicode-aware) alongside **Audius** and **Radio Browser** in parallel. Source badges indicate whether each result is `Local`, `Audius`, `Radio Browser`, `Internet Archive`, `OpenSubsonic`, or `Jellyfin`.
3. **Explore & Regional Radio**: Browse **Explore** for trending Audius tracks and live regional radio stations (Kannada, Telugu, Hindi, Tamil, English).

## Playback & Audio DSP

- **Player Bar Controls**: Play/Pause (`Space`), Previous/Next, Seek bar, Shuffle, Repeat (`Off` / `All` / `One`), Volume, **Lyrics**, **Equalizer**, **Queue**, **Mini-Player**, and **Full-Screen Now Playing**.
- **Equalizer & DSP (`EqPanel`)**:
  - Adjust 10 frequency bands (`31 Hz` – `16 kHz`), **Preamp**, **Bass Boost**, and **Playback Speed**.
  - Use **Stereo Balance** (`-1.0` Left to `+1.0` Right), **Mono Downmix**, and **Fade-In Transition (ms)** for smooth track starts.
  - Enable **Clipping Prevention** and **ReplayGain / Normalization** in **Settings** or **Equalizer**.

## Playlists & Library Maintenance

- **Create Playlist**: Click `+` next to **PLAYLISTS** in the left sidebar.
- **Add / Remove Tracks**: Use the **+ Playlist** dropdown on any track row to add it to a playlist, or click **Remove** while viewing a playlist.
- **Export M3U8**: Open any playlist and click **Copy M3U8** to copy an `#EXTM3U` playlist to the clipboard.
- **Prune Missing Files**: Use **Prune Missing** in **Your Library** or **Settings** to remove stale entries for deleted local files.

## Background Playback & Windows Integration

- Closing the main window minimizes PulseWave to the **System Tray** while audio continues playing; right-click the tray icon to **Show**, **Play/Pause**, **Next**, or **Quit**.
- Hardware media keys and the Windows System Media Transport Controls (SMTC) overlay synchronize with the active track.
