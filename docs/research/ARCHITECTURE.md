# Spotify Windows Desktop Application — System Architecture

> [!IMPORTANT]
> **Observation vs. Inference**: Every component, protocol, and library named below is backed by direct static or runtime inspection of the installed package. Relationships where internal C++ control flow inside `Spotify.dll` was not decompiled (as Ghidra/IDA are not configured) are explicitly marked as **[Inferred]**.

---

## 1. High-Level Multi-Process Architecture

Spotify for Windows is **not** an Electron application (confirmed by REA `analyze_javascript_application` `ev_b158567dbe145c51...`: `electron.browser_windows: 0`, and absence of `node.dll`/`electron.exe`). Instead, it is a **native C++ desktop application (`Spotify.dll`) embedding Chromium Embedded Framework (`libcef.dll`)** and packaged as an **MSIX/AppX** container.

```mermaid
flowchart TB
    subgraph WindowsOS["Windows 10/11 Host & AppX Container"]
        Migrator["SpotifyMigrator.exe (AppX EntryPoint)"]
        Startup["SpotifyStartupTask.exe (Startup Task)"]
        Runtime["RuntimeComponent.dll (WinRT AppService: spotify.partnerApi)"]
        GameBar["SpotifyXboxGamebarWebView.exe (WebView2 + Xbox Game Bar SDK)"]
        Launcher["SpotifyLauncher.exe (Background Launcher / WinHTTP)"]
        CLI["spotify_cli.exe & save-to-spotify.exe (Go 1.26.5)"]
    end

    subgraph CoreHost["Spotify.exe (Browser Process) + Spotify.dll (47 MB C++ Core)"]
        CEFHost["CEF Browser Host (libcef.dll 156.0.15)"]
        Esperanto["sp:// & Esperanto / Cosmos IPC Bridge"]
        AudioEngine["Native Audio Pipeline (WASAPI / IAudioClient, Vorbis, FLAC, MP3, pffft, libsamplerate)"]
        StorageEngine["Local Storage Engine (LevelDB, LMDB, Protobuf, Storage/)"]
        NetEngine["Native Networking (Boost.Asio, OpenSSL, HACL*)"]
        WinRTInteg["Windows Media Integration (SMTC, Bluetooth, Toast COM)"]
    end

    subgraph CEFSubprocesses["Chromium Subprocesses"]
        Renderer["Spotify.exe --type=renderer (XPUI React 18 SPA)"]
        GPU["Spotify.exe --type=gpu-process (D3D11 / Vulkan / SwiftShader)"]
        NetSvc["Spotify.exe --type=utility (NetworkService)"]
        StorageSvc["Spotify.exe --type=utility (StorageService)"]
        CDM["Spotify.exe --type=utility (CdmServiceBroker / Widevine 4.10.3112.0)"]
        Crashpad["Spotify.exe --type=crashpad-handler"]
    end

    Migrator --> CoreHost
    CoreHost <--> Renderer
    CoreHost <--> GPU
    CoreHost <--> NetSvc
    CoreHost <--> StorageSvc
    CoreHost <--> CDM
    CoreHost --> Crashpad
    Renderer <-->|"sp:// & Esperanto RPC"| Esperanto
    Esperanto --> AudioEngine
    Esperanto --> StorageEngine
    Esperanto --> NetEngine
    AudioEngine --> WinRTInteg
```

---

## 2. Frontend Architecture & UI Rendering

* **Observed**:
  * The UI is served from `Apps/xpui.spa` (628 files) and `Apps/login.spa` (139 files) into the CEF `--type=renderer` process.
  * `xpui/index.html` loads `/xpui-snapshot.js` and `/xpui-snapshot.css` with `v8_context_snapshot.bin` for fast V8 startup.
  * REA `analyze_javascript_application` (`ev_b158567dbe145c51...`) on `xpui-snapshot.js` and core route chunks parsed `99,362` AST nodes across `49` recovered modules with `0` parse failures, confirming a **Webpack** bundle (`__webpack_modules__`, dynamic chunk loader `n.e`).
  * `ui-licenses.html` confirms **React 18.3.1** (with `react-aria`, `styled-components` via `<style data-styled="active">`, `@tanstack/react-query@5.102.2`, `lottie-web@5.13.0`, and `idb@7.1.1`).
  * Document Picture-in-Picture mini-player is enabled via `--enable-blink-features=DocumentPictureInPictureCefOptions` and implemented in `pip-mini-player-snapshot.js` / `xpui-pip-mini-player.js`.
  * A secondary UI exists in `ui/xbox-gamebar.js` rendered inside **Microsoft Edge WebView2** (`Microsoft.Web.WebView2.Core.dll`) by `SpotifyXboxGamebarWebView.exe`.

---

## 3. IPC & Native-to-Web Bridge

* **Observed**:
  * `Spotify.dll` registers internal `sp://` scheme handlers and **Esperanto** (`sp://esperanto/`) / **Cosmos** (`cosmos`) endpoints.
  * Observed `sp://` routes in `Spotify.dll` and `xpui`:
    * `sp://_routes`
    * `sp://esperanto/` (cross-language RPC/Protobuf serialization bridge)
    * `sp://desktop/v1/browse_for_folder`, `sp://desktop/v1/clipboard`, `sp://desktop/v1/shutdown`
    * `sp://videoplayer/v1/{advance,commands,error,event,state}`
    * `sp://logging/v1/`, `v2/`, `v3/`
    * `sp://messages/v1/container/control`
    * `sp://auth/v1/token_web_auth`
* **[Inferred]**: The React frontend communicates with `Spotify.dll` primarily over `sp://` / Esperanto messages (serialized with Protobuf/JSON) rather than direct Node.js IPC, allowing the same XPUI web bundle to run across desktop and web targets.

---

## 4. Backend Communication Architecture

```mermaid
sequenceDiagram
    participant UI as XPUI Renderer (React + TanStack Query)
    participant Core as Spotify.dll (Boost.Asio + OpenSSL)
    participant AP as apresolve.spotify.com
    participant GQL as api-partner.spotify.com (Pathfinder GraphQL)
    participant SP as spclient.wg.spotify.com
    participant Dealer as Dealer (WebSocket Push)

    UI->>Core: Playback / Metadata / Auth Request (sp://esperanto/)
    Core->>AP: Resolve Access Point & Edge Endpoints
    UI->>GQL: Pathfinder GraphQL Queries (Home, Search, Library, Artist)
    UI->>SP: Internal Client API / Playback / Telemetry
    Dealer-->>UI: Real-time Push Events (Connect state, Library updates)
```

* **Observed Domains** (`xpui/index.html`, `Spotify.dll`, `xpui/*.js`):
  * `https://apresolve.spotify.com` — Access Point (AP) discovery.
  * `https://api.spotify.com` — Public Web API.
  * `https://api-partner.spotify.com` — **Pathfinder** GraphQL API (evidenced by `PathfinderError` and `harmony.pathfinder_decorator` in `5135.js` / `vendor~pip-mini-player-snapshot.js`).
  * `https://spclient.wg.spotify.com` — Internal Spotify client services.
  * `https://exp.wg.spotify.com` — Feature experimentation / A/B testing.
  * `https://pixel.spotify.com` & `https://pixel-static.spotify.com` — Telemetry/analytics.
  * `https://i.scdn.co`, `https://mosaic.scdn.co`, `https://lineup-images.scdn.co`, `https://daily-mix.scdn.co`, `https://pl.scdn.co`, `https://open.spotifycdn.com` — Media & asset CDNs.
  * **Dealer** (`DEALER_CONNECTION_ERROR` in `vendor~pip-mini-player-snapshot.js`) — WebSocket push channel for real-time state sync.

---

## 5. Audio Playback Architecture

* **Observed**:
  * **Windows Audio Output**: `Spotify.exe` loads `AUDIOSES.DLL` and `WINMM.dll`; `Spotify.dll` contains `WASAPI` and `IAudioClient` strings, confirming Windows Audio Session API (WASAPI) output.
  * **Codecs & DSP** (`native-licenses.html` + `Spotify.dll` strings):
    * **Ogg Vorbis** (`libogg`, `libvorbis`) — Primary streaming codec.
    * **FLAC** (`flac`) — Lossless audio decoding.
    * **MP3** (`minimp3`) — Local files / legacy MP3 playback.
    * **AAC** (`AAC` string in `Spotify.dll`) — Podcast/video/web audio.
    * **Resampling & DSP**: `libsamplerate` (sample rate conversion), `pffft` (FFT for equalizer/crossfade/visualization), `Loudness` / `normalization` / `Crossfade` / `equalizer` in `Spotify.dll`.
  * **DRM**: `WidevineCdm\4.10.3112.0\` and `media.mojom.CdmServiceBroker` utility process (`Spotify.exe` PID `107572`).
  * **OS Media Controls**: `Spotify.dll` references `Windows.Media.SystemMediaTransportControls` and `Windows.Media.SystemMediaTransportControlsTimelineProperties` (UTF-16LE WinRT), plus `Windows.Devices.Bluetooth.dll` for audio device enumeration.

---

## 6. Local Storage, Caching & Network Ports

* **Observed Storage Engines**:
  * **LevelDB** (`leveldb` + `snappy` in `native-licenses.html`): Used in `LocalState\Spotify\public.ldb` and `Launcher\public.ldb`.
  * **LMDB** (`lmdb` in `native-licenses.html`): Memory-mapped key-value store **[Inferred: used for high-speed metadata/offline/cache indexing]**.
  * **Protobuf** (`protobuf` in `native-licenses.html`): `cal_v1_ec.pb`, `cr_ri.pb`, `ct.pb`.
  * **IndexedDB** (`idb@7.1.1`, `idb-keyval@6.3.0`): Browser-side persistence inside CEF `LocalCache\Spotify\Default\`.
* **Observed Firewall / Local Network Ports** (`AppxManifest.xml`):
  * TCP `4371–4379`, `4381–4390`, `8080–8082`, `8443` — Local RPC & Loopback Redirect Server (OAuth / partner integrations).
  * TCP/UDP `8088` — Chrome Remote Debugging (disabled/gated in production).
  * UDP `57621` & TCP `57621–57631` — Local File Sync Discovery & Sync (Spotify Connect / local files sync).

---

## 7. Public APIs & Windows Integration Mechanisms

* **AppService Partner API**: `RuntimeComponent.dll` exposes `spotify.partnerApi` (`SupportsRemoteSystems="true"`) via `RuntimeComponent.AppServiceTask`.
* **URI & Web-to-App Activation**: `spotify:` protocol and `open.spotify.com` / `open-local.spotify.com` AppUriHandlers.
* **Xbox Game Bar Widget**: `SpotifyXboxGamebarWebView.exe` registers `microsoft.gameBarUIExtension` (`SpotifyWidget`).
* **Toast Notifications**: COM `ExeServer` activators (`Spotify.exe` and `SpotifyLauncher.exe`) with `-ToastActivated`.
* **CLI Tools**: `spotify_cli.exe` and `save-to-spotify.exe` (`github.com/spotify/save-to-spotify`).
