# Spotify Windows Desktop Application — Discovery Report

> [!NOTE]
> **Scope & Safety**: All findings were gathered via read-only static inspection and passive process observation. No original application files were modified, and no user credentials, tokens, cookies, private playlists, or protected media streams were accessed or extracted.
>
> **Workspace Note**: The active shell workspace (`C:\WINDOWS\system32`) is read-only for non-administrative users (`BUILTIN\Users:(RX)`). Accordingly, this documentation suite is written to the conversation artifact directory.

---

## 1. Installation Location & Exact Version

Both standard Win32 desktop paths (`%APPDATA%\Spotify`, `%LOCALAPPDATA%\Spotify`, `%ProgramFiles%\Spotify`, `%ProgramFiles(x86)%\Spotify`) and Microsoft Store (`Get-AppxPackage *Spotify*`) were checked.

| Attribute | Observed Value | Evidence Source |
| :--- | :--- | :--- |
| **Distribution Type** | Microsoft Store (MSIX / AppX) | `Get-AppxPackage *Spotify*` |
| **Package Name** | `SpotifyAB.SpotifyMusic` | `AppxManifest.xml` (`<Identity>`) |
| **Package Full Name** | `SpotifyAB.SpotifyMusic_1.313.2972.0_x64__zpdnekdrzrea0` | `Get-AppxPackage` |
| **AppX Version** | `1.313.2972.0` | `AppxManifest.xml` |
| **Internal Client Version** | `1.3.13.2972` | `Spotify.exe` / `Spotify.dll` PE VersionInfo & `crash_reporter.cfg` |
| **Architecture** | `x64` (`amd64`, PE32+) | `AppxManifest.xml`, REA PE analysis |
| **Install Location** | `C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1.313.2972.0_x64__zpdnekdrzrea0` | `Get-AppxPackage` |
| **Standard Desktop Install** | Not present | Directory checks returned absent |

---

## 2. Directory Structure

### 2.1 Installation Directory (`WindowsApps\SpotifyAB.SpotifyMusic_...`)

```text
SpotifyAB.SpotifyMusic_1.313.2972.0_x64__zpdnekdrzrea0/
├── Apps/
│   ├── login.spa                 (4.90 MB — ZIP-packaged login SPA, 139 files)
│   ├── xpui.spa                  (12.70 MB — ZIP-packaged main XPUI SPA, 628 files)
│   └── native-licenses.html      (71.4 KB — C/C++ third-party license disclosures)
├── AppxMetadata/
│   └── CodeIntegrity.cat
├── Assets/                       (86 PNG tile/logo assets)
├── locales/                      (76 items: .mo gettext translations + en-US.pak)
├── ui/                           (Xbox Game Bar WebView2 UI: index.html, xbox-gamebar.js, xbox-gamebar.css, fonts/, i18n/, images/)
├── WebView/
│   └── SpotifyWidgetWebview.xbf  (Compiled XAML binary for Xbox Game Bar widget)
├── AppxManifest.xml              (MSIX manifest: capabilities, extensions, firewall rules, entry points)
├── AppxBlockMap.xml / AppxSignature.p7x
├── crash_reporter.cfg            (Crashpad config pointing to crashdump.spotify.com:443)
├── Spotify.exe                   (4.13 MB — Main CEF host executable)
├── Spotify.dll                   (44.97 MB — Core native C++ engine, exports RunWinMain)
├── SpotifyLauncher.exe           (9.96 MB — Background launcher/updater helper)
├── SpotifyMigrator.exe           (0.78 MB — AppX primary EntryPoint / migration helper)
├── SpotifyStartupTask.exe        (0.15 MB — Windows startup task launcher)
├── SpotifyXboxGamebarWebView.exe (0.99 MB — C++/WinRT Xbox Game Bar widget host)
├── save-to-spotify.exe           (10.37 MB — Go 1.26.5 CLI/helper binary)
├── spotify_cli.exe               (2.43 MB — Native CLI executable)
├── spotify_gpu_probe.exe         (6.22 MB — Direct3D 11 / DXGI GPU capability probe)
├── crashpad_handler.exe          (0.75 MB — Out-of-process Crashpad reporter)
├── libcef.dll                    (280.69 MB — Chromium Embedded Framework 156.0.15 / Chromium 156.0.8078.80)
├── chrome_elf.dll                (2.71 MB — Chromium ELF loader/sandbox helper)
├── d3dcompiler_47.dll            (4.53 MB — Direct3D HLSL compiler)
├── vk_swiftshader.dll / vulkan-1.dll (Software & hardware Vulkan loaders)
├── Microsoft.Web.WebView2.Core.dll / .winmd (WebView2 1.0.2849.39 for Game Bar)
├── Microsoft.Gaming.XboxGameBar.dll / .winmd (Xbox Game Bar SDK 7.325.11061.0)
├── RuntimeComponent.dll / .winmd (1.76 MB — WinRT background & AppService tasks)
├── uet_dll_wrapper.dll           (0.17 MB — Microsoft UET click tracking wrapper)
└── icudtl.dat, v8_context_snapshot.bin, resources.pak, chrome_100_percent.pak, chrome_200_percent.pak
```

### 2.2 Local Storage & Cache Directory (`%LOCALAPPDATA%\Packages\SpotifyAB.SpotifyMusic_zpdnekdrzrea0`)

Observed directory layout (file contents of user-specific stores were **not** inspected):

* **`LocalState\Spotify\`**:
  * `Storage\` — Offline/media cache container (`index.dat`, `0` subdirs currently populated).
  * `Users\<user-id>-user\` — Per-user state directory.
  * `public.ldb\` — LevelDB database (`CURRENT`, `LOCK`, `LOG`, `MANIFEST-000002`, `.log`).
  * Protobuf state files: `cal_v1_ec.pb`, `cr_ri.pb`, `ct.pb`.
  * Binary bank/counter files: `offline.bnk`, `hosts.bnk`, `es_counters.dat`, `pe_counters.dat`.
  * Settings/prefs: `prefs`, `device_settings`, `user_settings`, `ad-device-state`, `content_settings`.
  * `Launcher\` — Launcher-specific `public.ldb`, `es_counters.dat`, `inst_id`, `unauth_properties.bin`.
* **`LocalCache\Spotify\`**:
  * Chromium/CEF `--user-data-dir` profile (`Default/` with `Network/`, `Local Storage/`, `History`, `Web Data`, `Preferences`, `GrShaderCache/`, `ShaderCache/`, `GPUPersistentCache/DawnGraphiteCache/`, `WidevineCdm\4.10.3112.0\`, `User Data\Crashpad\`).
* **`Settings\`**: `settings.dat`, `roaming.lock`.

---

## 3. Executables & DLL Dependencies

| Binary | Size (MB) | Version | Language / Runtime (Observed) | Key Imports / Exports & Role | REA Evidence ID |
| :--- | :---: | :--- | :--- | :--- | :--- |
| `Spotify.exe` | 4.13 | `1.3.13.2972` | Native C/C++ (PE32+) | Imports `chrome_elf.dll`, `KERNEL32.dll`, `ntdll.dll`, `VERSION.dll`. Exports `GetHandleVerifier`, `IsSandboxedProcess`, `RunInstaller`, `SetLogFatalCrashKey`. | `ev_7ca95eb125e3a6ae...` (`inspect_pe_resources`) |
| `Spotify.dll` | 44.97 | `1.3.13.2972` | Native C/C++ (PE32+) | Exports `RunWinMain`. Core client engine (audio, networking, storage, Esperanto/Cosmos bridge). Dynamically loads `libcef.dll`, `AUDIOSES.DLL`, `Windows.Media.dll`, `WINMM.dll`. | `ev_01ec43b0b0d1f07a...` (`inspect_rust_binary` — no `.dep-v0`) |
| `libcef.dll` | 280.69 | `156.0.15+gcf671c0+chromium-156.0.8078.80` | Native C/C++ | Chromium Embedded Framework host runtime. | PE VersionInfo |
| `SpotifyLauncher.exe` | 9.96 | `1.3.13.2972` | Native C/C++ + WinRT | Imports `WINHTTP.dll`, `WS2_32.dll`, `MSWSOCK.dll`, `DNSAPI.dll`, `WTSAPI32.dll`, `dbghelp.dll`. Background launcher & update helper. | PE header inspection |
| `SpotifyMigrator.exe` | 0.78 | `1.3.13.2972` | Native C/C++ + WinRT | Primary AppX `Application` EntryPoint (`AppxManifest.xml`). Handles desktop-to-Store migration or launches `Spotify.exe`. | `AppxManifest.xml` & PE inspection |
| `SpotifyStartupTask.exe` | 0.15 | `1.3.13.2972` | Native C/C++ | Windows startup task launcher (`SHELL32.dll`, `USER32.dll`, `KERNEL32.dll`). | `AppxManifest.xml` & PE inspection |
| `save-to-spotify.exe` | 10.37 | `v0.1.5` | **Go (`go1.26.5`)** | Module `github.com/spotify/save-to-spotify`, `CGO_ENABLED=0`, commit `d343fd8`. | `ev_851e81bac6f488c6...` (`inspect_go_binary`) |
| `spotify_cli.exe` | 2.43 | `1.3.13.2972` | Native C/C++ + WinRT | Imports `gdiplus.dll`, `WS2_32.dll`, `SHELL32.dll`, WinRT. Registered as `spotify_cli.exe` AppExecutionAlias. | `ev_cb08d5fca3512008...` (`inspect_go_binary` — non-Go) |
| `spotify_gpu_probe.exe` | 6.22 | N/A | Native C/C++ | Imports `d3d11.dll`, `dxgi.dll`, `dwmapi.dll`, `setupapi.dll`. Probes GPU/Direct3D capabilities. | `ev_796e07f148b8b815...` (`inspect_go_binary` — non-Go) |
| `SpotifyXboxGamebarWebView.exe` | 0.99 | `0.300.30.0` | Native C++/WinRT (UWP) | Imports `MSVCP140_APP.dll`, `VCRUNTIME140_APP.dll`. Hosts Xbox Game Bar widget via WebView2. | `ev_9acfd35bf5d3bfcd...` (`inspect_managed_artifact` — `not-managed`) |
| `RuntimeComponent.dll` | 1.76 | `1.3.13.2972` | Native C++/WinRT | Exports `DllCanUnloadNow`, `DllGetActivationFactory`. Implements `UpdateTask`, `PreinstallTask`, `SessionConnectedTask`, `AppServiceTask` (`spotify.partnerApi`). | `AppxManifest.xml` & PE inspection |
| `uet_dll_wrapper.dll` | 0.17 | `1.3.13.2972` | Native C/C++ | Exports `sp_init_uet`, `sp_deinit_uet`, `sp_get_uet_click_id`. Imports `WINHTTP.dll`. | PE inspection |

---

## 4. Running Processes, Subprocesses & Resource Utilization

Observed via `Win32_Process` and `Get-Process` during active Spotify execution:

| PID | Process Name | Role / `--type` Flag | Working Set (MB) |
| :--- | :--- | :--- | :---: |
| `108088` | `Spotify.exe` | Browser / Main host process (`Spotify.exe`) | `191.18` |
| `89016` | `Spotify.exe` | `--type=renderer` (XPUI React UI, `--enable-blink-features=DocumentPictureInPictureCefOptions`) | `157.27` |
| `84680` | `Spotify.exe` | `--type=gpu-process` (Chromium GPU compositing) | `59.85` |
| `105036` | `SpotifyLauncher.exe` | Background launcher / helper process (child of `108088`) | `50.83` |
| `101108` | `Spotify.exe` | `--type=utility --utility-sub-type=network.mojom.NetworkService` | `42.54` |
| `107572` | `Spotify.exe` | `--type=utility --utility-sub-type=media.mojom.CdmServiceBroker` (Widevine CDM) | `36.31` |
| `114240` | `Spotify.exe` | `--type=utility --utility-sub-type=storage.mojom.StorageService` | `23.12` |
| `118964` | `Spotify.exe` | `--type=crashpad-handler` (Crash reporting) | `8.13` |
| **Total** | **8 processes** | **Combined Working Set** | **~569.23 MB** |

* **Windows Services / Scheduled Tasks**: No persistent Windows Services (`Get-Service *Spotify*`) or Scheduled Tasks (`Get-ScheduledTask *Spotify*`) were observed; background lifecycle is managed via AppX extensions (`windows.updateTask`, `windows.backgroundTasks`, `windows.startupTask`, `windows.appService`).

---

## 5. Configuration Files & Entry Points

* **Application Entry Points** (`AppxManifest.xml`):
  1. `SpotifyMigrator.exe` — Primary `Spotify` application entry point and `Spotify.exe` `AppExecutionAlias`.
  2. `SpotifyStartupTask.exe` — `windows.startupTask` (disabled by default: `Enabled="false"`).
  3. `spotify_cli.exe` — `SpotifyCli` `fullTrustProcess` and `spotify_cli.exe` alias.
  4. `SpotifyLauncher.exe` — `SpotifyLauncher` `fullTrustProcess` and toast COM activator.
  5. `SpotifyXboxGamebarWebView.exe` — `microsoft.gameBarUIExtension` (`SpotifyWidget`).
  6. `RuntimeComponent.dll` — In-process WinRT server for `spotify.partnerApi` AppService and system events.
* **Protocol & URI Handlers**:
  * Custom URI scheme: `spotify:` (`--protocol-uri="%1"`).
  * App URI handlers: `https://open.spotify.com` and `https://open-local.spotify.com` (`--web-to-app-activation`).
* **Frontend Entry Points**:
  * Main UI: `Apps/xpui.spa` -> `index.html` -> `/xpui-snapshot.js` & `/xpui-snapshot.css`.
  * Login UI: `Apps/login.spa` -> `index.html` -> `/login.js` & `/login.css`.
  * Xbox Game Bar UI: `ui/index.html` -> `xbox-gamebar.js` & `xbox-gamebar.css`.
* **Crashpad Config** (`crash_reporter.cfg`): Reports to `https://crashdump.spotify.com:443` with crash keys including `user_id`, `device_id`, `tc_build_id`, `now_playing_uri`, `StartupTime`, `gabito_correlation_id`.
