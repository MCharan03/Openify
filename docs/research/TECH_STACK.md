# Spotify Windows Desktop Application — Technology Stack

All technologies listed below are directly supported by observed binaries, `AppxManifest.xml`, `Apps/native-licenses.html`, `Apps/xpui.spa` (`ui-licenses.html`, `index.html`, `xpui-snapshot.js`), and REA tool outputs.

---

## 1. Programming Languages Supported by Evidence

| Language | Evidence Source | Where Used |
| :--- | :--- | :--- |
| **C / C++** | Native PE32+ binaries (`Spotify.exe`, `Spotify.dll`, `libcef.dll`, `SpotifyLauncher.exe`, `RuntimeComponent.dll`, `SpotifyXboxGamebarWebView.exe`, `uet_dll_wrapper.dll`), `MSVCP140*.dll`, `VCRUNTIME140*.dll`, `native-licenses.html` (`boost`, `asio`, `tl::expected`) | Core desktop engine, CEF host, audio DSP/decoding, WinRT components, Game Bar widget |
| **TypeScript / JavaScript** | `Apps/xpui.spa` (201 `.js` files), `Apps/login.spa` (5 `.js` files), `ui/xbox-gamebar.js`, `ui-licenses.html` (`typescript@5.9.3`), REA `ev_b158567dbe145c51...` | Main XPUI frontend, Login SPA, Xbox Game Bar widget UI |
| **Go (`go1.26.5`)** | REA `inspect_go_binary` (`ev_851e81bac6f488c6...`) on `save-to-spotify.exe` (`github.com/spotify/save-to-spotify` v0.1.5, `CGO_ENABLED=0`) | `save-to-spotify.exe` companion binary |
| **HTML5 / CSS3 / XAML** | `xpui/index.html`, `xpui-snapshot.css`, `ui/index.html`, `App.xbf`, `WebView/SpotifyWidgetWebview.xbf` | UI markup, styling (`styled-components` / Encore), UWP XAML widget shell |

---

## 2. Application & UI Frameworks

| Technology | Version (Observed) | Purpose | Evidence |
| :--- | :--- | :--- | :--- |
| **Chromium Embedded Framework (CEF)** | `156.0.15+gcf671c0+chromium-156.0.8078.80` | Multi-process HTML5/V8/GPU rendering host | `libcef.dll` FileVersion, `Spotify.exe` process args |
| **Microsoft Edge WebView2** | `1.0.2849.39` | Lightweight web host for Xbox Game Bar widget | `Microsoft.Web.WebView2.Core.dll`, `AppxManifest.xml` |
| **Windows App SDK / WinRT** | `Microsoft.WindowsAppRuntime.1.5` | Notifications, AppService (`spotify.partnerApi`), SMTC, background tasks | `AppxManifest.xml`, `RuntimeComponent.dll` |
| **React & ReactDOM** | `18.3.1` (and `19.2.3` in workspace deps) | Declarative component UI framework | `ui-licenses.html` |
| **React Aria / Focus Trap** | `react-aria@3.45.0 / 3.52.1`, `focus-trap@6.9.4` | Accessible UI primitives and keyboard navigation | `ui-licenses.html` |
| **Encore Design System + styled-components** | N/A | Spotify's design tokens (`encore-dark-theme`), `SpotifyMixUI` fonts, CSS-in-JS | `xpui/index.html` |
| **Lottie (`lottie-web`)** | `5.13.0` | Vector animations in XPUI | `ui-licenses.html`, `lottie-animation.js` |
| **Webpack** | N/A | Module bundling and lazy route chunking (`__webpack_modules__`, `n.e`) | `xpui-snapshot.js` |

---

## 3. State Management, Data Fetching & Serialization

| Technology | Version (Observed) | Purpose | Evidence |
| :--- | :--- | :--- | :--- |
| **TanStack Query** | `@tanstack/react-query@5.102.2` | Server-state caching, persistence, and query invalidation | `ui-licenses.html` |
| **GraphQL & Pathfinder** | `graphql@16.14.2`, `graphql-ws@6.2.1` | Structured metadata queries against `api-partner.spotify.com` | `ui-licenses.html`, `5135.js` (`PathfinderError`) |
| **Protocol Buffers** | `protobuf` (C++), `protobufjs@7.6.5/7.6.6` (JS) | Binary serialization for Esperanto IPC and local `.pb` state files | `native-licenses.html`, `ui-licenses.html`, `LocalState\Spotify\*.pb` |
| **IndexedDB (`idb`)** | `idb@7.1.1`, `idb-keyval@6.3.0` | Client-side persistent caching in CEF | `ui-licenses.html` |

---

## 4. Audio, Media & DRM Stack

| Technology | Purpose | Evidence |
| :--- | :--- | :--- |
| **WASAPI (`IAudioClient`)** | Low-latency Windows audio output | `AUDIOSES.DLL` loaded, `WASAPI`/`IAudioClient` in `Spotify.dll` |
| **libogg & libvorbis** | Ogg Vorbis audio stream decoding | `native-licenses.html`, `VORBIS`/`ogg` in `Spotify.dll` |
| **FLAC** | Lossless FLAC decoding | `native-licenses.html`, `FLAC` in `Spotify.dll` |
| **minimp3** | Lightweight MP3 decoding (local files) | `native-licenses.html`, `MP3` in `Spotify.dll` |
| **libsamplerate** | High-quality audio sample rate conversion | `native-licenses.html` |
| **pffft** | Fast Fourier Transform for audio DSP / EQ / visualization | `native-licenses.html` |
| **Widevine CDM** | `4.10.3112.0` — Encrypted Media Extensions (EME) DRM | `LocalCache\Spotify\WidevineCdm\`, `CdmServiceBroker` process |
| **Windows SMTC** | System Media Transport Controls (lock screen, media keys) | `Windows.Media.SystemMediaTransportControls` in `Spotify.dll` |

---

## 5. Native Networking, Storage, Crypto & Diagnostics

| Technology | Purpose | Evidence |
| :--- | :--- | :--- |
| **Boost & Asio** | C++ utilities and asynchronous network/I/O event loop | `native-licenses.html` |
| **OpenSSL & HACL\*** | TLS transport and verified cryptographic primitives | `native-licenses.html` |
| **LevelDB + Snappy** | Embedded key-value storage with compression (`public.ldb`) | `native-licenses.html`, `LocalState\Spotify\public.ldb` |
| **LMDB** | Memory-mapped transactional key-value store | `native-licenses.html` |
| **Crashpad** | Out-of-process crash dump collection (`crashdump.spotify.com`) | `crashpad_handler.exe`, `crash_reporter.cfg` |
| **MinHook / HDE64** | x64 instruction-length disassembler / API hooking | `native-licenses.html` (`hde64`) |
| **Microsoft UET Wrapper** | Attribution/click ID tracking (`sp_init_uet`, `sp_get_uet_click_id`) | `uet_dll_wrapper.dll` |
