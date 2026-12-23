# Provider Capability Matrix — PulseWave 2.0.0-alpha.1

Served live to the UI via `get_provider_capabilities` (`src-tauri/src/sources/mod.rs`):

| Provider | Full-Track | Live Radio | Auth / Key | Subscription Required | Native Rust DSP | Restrictions |
| --- | --- | --- | --- | --- | --- | --- |
| **Local Music Library** | Yes | No | No | No | **Yes** | User-owned files only |
| **Audius** | Yes | No | No | No | **Yes** | Indie & user uploads; gated tracks excluded |
| **Radio Browser** | No | **Yes** | Custom `User-Agent` | No | **Yes** | Live broadcast only (not on-demand) |
| **Internet Archive** | Yes | No | No | No | **Yes** | Public domain & `etree` live concerts |
| **Jamendo** | Yes | No | User `client_id` | No | **Yes** | Non-commercial Creative Commons API |
| **SoundCloud** | Yes (`streamable=true`) | No | Artist Pro `client_id` | **Yes (Developer Artist Pro)** | **Yes** | Config-gated; respects uploader stream flags |
| **Navidrome / OpenSubsonic** | Yes | No | Server + token/salt | No (Self-hosted) | **Yes** | User's personal server |
| **Jellyfin** | Yes | No | Server + API key | No (Self-hosted) | **Yes** | User's personal server |
| **ListenBrainz + MusicBrainz** | Metadata only | No | Opt-in token for scrobbling | No | N/A | Recommendations & MBID lookup only |
