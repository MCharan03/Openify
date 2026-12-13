# Spotify Windows Desktop Application — Observable Features Inventory

Every feature listed below is directly evidenced by named route/component bundles in `Apps/xpui.spa`, `Apps/login.spa`, `AppxManifest.xml`, `ui/`, or native binaries.

---

## 1. Core Audio & Video Playback

* **Now Playing Bar & Queue Controls**: Track metadata, play/pause, skip, seek, shuffle, repeat, volume (`dwp-now-playing-bar.js`).
* **Audio Processing**: Crossfade, loudness normalization, equalizer (`Spotify.dll` strings; `libsamplerate`, `pffft`).
* **Picture-in-Picture (PiP) Mini-Player**: Floating always-on-top mini-player using Blink Document PiP (`pip-mini-player-snapshot.js`, `xpui-pip-mini-player.js`, `--enable-blink-features=DocumentPictureInPictureCefOptions`).
* **Video & Canvas Playback**: Integrated video player and parked video surface (`dwp-video-player.js`, `dwp-video-takeover.js`, `sp://videoplayer/v1`, `#video-player-parking-surface` in `xpui/index.html`).
* **Synced Lyrics**: Dedicated lyrics route (`xpui-routes-lyrics.js`).
* **Local Files Playback & Sync**: Local audio file library view (`xpui-routes-collection-local-files.js`), folder picker (`sp://desktop/v1/browse_for_folder`), and local file sync firewall rules (TCP `57621–57631`, UDP `57621`).

---

## 2. Discovery, Home, Browse & Search

* **Home & Personalized Feeds**: Modular home feed with filter chips and subfeeds (`home-v2.js`, `home-v2-section.js`, `home-subfeed.js`, `dwp-home-chips-row.js`, `dwp-home-header.js`).
* **Browse & Cultural/Country Hubs**: Category browsing (`browse-v2.js`, `xpui-routes-country-hub.js`, `xpui-routes-cultural-moment-hub.js`).
* **Search & Recent Searches**: Full-text search across catalog and recent search history (`xpui-routes-search.js`, `xpui-routes-recent-searches.js`).
* **What's New Feed**: New releases from followed artists/podcasts (`dwp-whats-new-feed.js`).
* **AI / Prompted Playlists**: Prompt-based playlist generation (`dwp-promptedPlaylists.js`).
* **Taste Profile & Listening Stats**: Listening statistics and Sound Capsule modals (`xpui-routes-taste-profile.js`, `listening-stats-modal.js`, `your-sound-capsule-modal.js`).

---

## 3. Library, Playlists & Catalog Pages

* **Your Library (X)**: Sidebar/grid library management (`xpui-routes-your-library-x.js`).
* **Liked Songs & Saved Episodes**: Dedicated collection routes (`xpui-routes-collection-songs.js`, `xpui-routes-collection-episodes.js`).
* **Playlist Management**: Creation, editing, and playlist detail views (`xpui-routes-create-playlist.js`, `xpui-routes-playlist.js`, `playlist-leavebehinds.js`).
* **Entity Detail Views**:
  * Artists & Labels (`xpui-routes-artist.js`, `xpui-routes-label.js`, `xpui-routes-label-artists.js`).
  * Albums & Pre-releases (`xpui-routes-album.js`, `xpui-routes-album-prerelease.js`).
  * Tracks (`xpui-routes-track.js`, `xpui-routes-track-v2.js`).
  * Recently Played & Recents (`xpui-routes-recently-played.js`, `xpui-routes-recents.js`).

---

## 4. Podcasts, Shows & Live Events

* **Podcast Shows, Episodes & Chapters**: Show pages, episode details, chapter navigation, and "More Like This" (`xpui-routes-show.js`, `xpui-routes-episode.js`, `xpui-routes-podcast-chapter.js`, `xpui-routes-show-more-like-this.js`).
* **Podcast Charts**: Top podcast rankings (`podcast-charts.js`, `podcast-charts-hub.js`).
* **Concerts & Venues**: Live event discovery, saved concerts, and venue pages (`xpui-routes-concert.js`, `xpui-routes-concert-campaign.js`, `xpui-routes-collection-concerts.js`, `xpui-routes-venues.js`, `concerts-on-tour-playlist-card.js`).

---

## 5. Social, Sharing & Monetization Surfaces

* **Blend Playlists**: Shared taste playlists (`xpui-routes-blend.js`).
* **Friend Activity / Buddy Feed**: Real-time listening activity (`xpui-routes-buddy-feed.js`).
* **User Comments & Social Prompting**: Episode/track social interactions (`dwp-user-comments.js`, `dwp-socialPrompting.js`).
* **User Profiles**: Public profile pages (`xpui-routes-profile.js`).
* **Ads & Premium Upsell**: Home ad containers, show ads, and Premium upsell pages (`home-ads-container.js`, `xpui-routes-all-show-ads.js`, `xpui-routes-premium-page.js`, `dwp-premium-upsell-page.js`).

---

## 6. Windows OS & Ecosystem Integration

* **System Media Transport Controls (SMTC)**: Hardware media keys and Windows volume/media flyout integration (`Spotify.dll`).
* **Xbox Game Bar Widget**: Overlay mini-player widget (`SpotifyXboxGamebarWebView.exe`, `ui/xbox-gamebar.js`).
* **Desktop Partner API**: Cross-app WinRT AppService (`spotify.partnerApi` in `RuntimeComponent.dll`).
* **Deep Linking & Web-to-App**: `spotify:` URI scheme and `open.spotify.com` links (`AppxManifest.xml`).
* **Offline Mode & Desktop Settings**: Offline browsing view and native preferences (`xpui-routes-offline-browse.js`, `dwp-offline-empty-state.js`, `xpui-routes-desktop-settings.js`, `xpui-desktop-modals.js`).
* **Localization**: 76 locale `.mo` files and 81 `.json` UI translation bundles.
* **Diagnostics & Debug**: Internal debug window, health check, and UBI instrumentation (`xpui-debug-window-contents.js`, `xpui-routes-health-check.js`, `ubi-highlighting.js`).
