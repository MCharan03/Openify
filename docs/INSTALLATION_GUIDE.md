# PulseWave Installation Guide (Windows 10 / 11 x64)

## Prerequisites
- **OS**: Windows 10 (1903+) or Windows 11 (64-bit)
- **WebView2 Runtime**: Microsoft Edge WebView2 Evergreen Runtime (verified on test host: `v158.0.4370.61`; pre-installed on Windows 11).

## Verify Checksums Before Installing

From `release\PulseWave-1.0.0-rc.1-win64\`:

```powershell
Get-FileHash .\pulsewave.exe -Algorithm SHA256
```

Expected SHA-256 for `pulsewave.exe`:
`9D44E9C21895302AF8FF70A8DD174ED0FC324F0C39135F01A630E0D01E401A59`

> **Note on Binary Signing:** `pulsewave.exe` is currently **unsigned**. Do not disable Windows Defender or SmartScreen; if Windows SmartScreen prompts on first launch, inspect the SHA-256 above before choosing to run it.

## Option 1: Per-User Installation (Recommended)

No administrator privileges are required. Installs to `%LOCALAPPDATA%\PulseWave` and creates Start Menu and Desktop shortcuts while preserving `%APPDATA%\com.pulsewave.musicplayer`.

```powershell
cd D:\project\Own\MusicPlayer\release\PulseWave-1.0.0-rc.1-win64
.\install.ps1
```

To skip the Desktop shortcut:

```powershell
.\install.ps1 -CreateDesktopShortcut:$false
```

## Option 2: Portable Execution

Copy `pulsewave.exe` to any user-writable folder and launch it directly. Database, artwork cache, and preferences are stored under `%APPDATA%\com.pulsewave.musicplayer`.

## Upgrading

Re-run `.\install.ps1`. Existing SQLite library data, playlists, listening history, and preferences in `%APPDATA%\com.pulsewave.musicplayer` are preserved automatically.

## Uninstallation

```powershell
& "$env:LOCALAPPDATA\PulseWave\uninstall.ps1"
```

To also delete your local library database and preferences:

```powershell
& "$env:LOCALAPPDATA\PulseWave\uninstall.ps1" -RemoveUserData
```

## Building From Source

```powershell
cd D:\project\Own\MusicPlayer
npm install
npm run build
cd src-tauri
cargo build --offline --release --features tauri/custom-protocol
```
