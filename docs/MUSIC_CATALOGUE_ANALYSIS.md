# PulseWave — Music Catalogue & Provider Analysis (M3.1)

| Provider | Auth | Search & Regional Coverage | Playback Permissions | Rate Limits & Caching | Cost & Limitations |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Local Files (`LocalSource`)** | None | Unlimited (ID3/Vorbis/FLAC/MP4, Kannada/Telugu/Hindi/Tamil/English) | Full offline playback | Disk I/O bound | $0; user-owned files |
| **Audius (`AudiusSource`)** | None for public read/stream | Tracks, Artists, Playlists, Trending; international indie | Full public tracks (`is_streamable` & `access.stream` enforced) | 10 req/s, 500k/mo free | $0; restricted/gated tracks excluded |
| **Radio Browser (`RadioBrowserSource`)** | Custom `User-Agent` | Live radio by language (`kannada`, `telugu`, `hindi`, `tamil`, `english`), country, tag | Live full-stream radio | Community mirrors; polite caching | $0; AGPL-3.0 open registry |
| **Internet Archive (`InternetArchiveSource`)** | None | `etree` live concerts, `opensource_audio`, audiobooks | Full MP3/FLAC/OGG | Polite throttling | $0; CC / Public Domain per item |
| **OpenSubsonic / Navidrome** | User server URL + token/salt | Full personal collection | Full streaming | Server-defined | $0 (self-hosted) |
| **Jellyfin** | User server URL + API key | Full personal collection | Full streaming | Server-defined | $0 (self-hosted) |
| **iTunes Search API** *(Evaluated, Not Used for Playback)* | None | Metadata & 30s `.m4p` previews only | **30s preview only**; Apple Store promotion required | ~20 req/min | **Excluded** from full-track playback |
