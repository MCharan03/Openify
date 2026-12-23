# UI Component Architecture — PulseWave 2.0.0-alpha.1

## 1. Shell & Layout Hierarchy (`src/App.tsx`)
1. **`TitleBar` (`src/components/TitleBar.tsx`)**: Custom frameless Windows title bar (`decorations: false`, `data-tauri-drag-region`) with original PulseWave vector wave emblem, integrated global search pill, quick theme cycler, `+ Add Folder`, and Minimize / Maximize-Restore / Close window controls.
2. **`Sidebar` (`src/components/Sidebar.tsx`)**: Collapsible (`68px` / `240px`) floating glass navigation rail (`Home`, `Explore`, `Search`, `Your Library`, `Recently Played`, `Liked Songs`, `Listening Stats`, `Playlists`, `Settings`).
3. **Main Workspace (`<main>`)**: Single scrollable `.pw-glass-panel` containing Home, Unified Search, Explore & Regional Radio, Library (Grid/List + Sorting + Prune), Album/Artist/Playlist detail pages, Stats, and tabbed Settings.
4. **Contextual Side Drawers**: `QueueDrawer`, `EqPanel` (with 16-band spectrum, 10-band EQ, Balance, Mono, Fade-In, Speed, Reset), and `LyricsDrawer` (auto-scrolling synced LRC, Focus Mode, +/-250ms offset).
5. **Floating Playback Dock (`PlayerBar`)**: Persistent bottom glass dock with artwork button, source/DSP badge, transport, scrubber, utility toggles, and volume.
6. **Immersive Overlays**: `NowPlayingFull` (dialog with large artwork, active synced lyric pill, spectrum, and glass dock) and `MiniPlayer` (compact draggable floating player with Always-on-Top pin).
