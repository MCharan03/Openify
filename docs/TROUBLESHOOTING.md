# PulseWave Troubleshooting Guide

## 1. Windows SmartScreen Warning on Launch
- **Cause**: `pulsewave.exe` in `1.0.0-rc.1` is unsigned.
- **Resolution**: Verify the SHA-256 hash matches `SHA256SUMS.txt` (`9d44e9c21895302af8ff70a8dd174ed0fc324f0c39135f01a630e0d01e401a59`) before running.

## 2. Online Streams Fail Behind a Corporate Proxy or Firewall
- **Cause**: `reqwest` uses `rustls` with strict TLS certificate validation. Intercepting proxies with untrusted root CAs are rejected (`UnknownIssuer`).
- **Resolution**: Use a standard internet connection or install the organization's root CA in the Windows trust store if using a native SChannel build. PulseWave never disables TLS verification.

## 3. Mainstream Film/Pop Songs Show Covers or Radio Instead of Original Studio Tracks
- **Cause**: Free public APIs (Audius, Internet Archive) host independent, remix, and user-uploaded content rather than licensed major-label catalogs.
- **Resolution**: Add your own local audio collection or connect a personal **Navidrome / OpenSubsonic** or **Jellyfin** server in **Settings**.

## 4. No Audio Output or Device Changed
- **Resolution**: Open **Settings** -> **Audio Output Device**, select the active playback device, and click **Play** again.

## 5. Missing Local Tracks After Moving Folders
- **Resolution**: Re-add the new folder in **Settings** and click **Prune Missing** in **Your Library** to clean up stale file paths.

## 6. Resetting Application State
User data lives at `%APPDATA%\com.pulsewave.musicplayer`. Back up `pulsewave.db` before deleting or resetting the folder.
