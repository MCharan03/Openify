# PulseWave — Burgundy Rose / Soft Light Dynamic Glass
## Product-wide design direction

The owner explicitly chose the 05 Burgundy Rose palette from the third reference and requested fresh, premium visuals. This is a new original PulseWave design direction, not a Spotify or third-party UI reproduction. Use the supplied material as visual inspiration only. Do not reuse external creative assets, code, music or branding without appropriate rights.

### Reference evidence

- https://www.instagram.com/reel/DghPd8WTK7o/ — code.xr dashboard-animation example (page was inspected; the visible reel frame and caption establish interactive transitions). Use its concept of smooth, deliberate motion, not its code or exact layout.
- https://www.instagram.com/reel/DhRg5cEnapJ/ — cartbysquidx overview of fourteen UI styles (page/frame inspected). Select a coherent combination: glassmorphism, restrained aurora gradients, spatial hierarchy, selective bento organization and dark mode. Do not combine all fourteen styles or imitate another design wholesale.
- https://www.instagram.com/p/DhDefI1mGh-/?img_index=6 — uiuxaadi / figma.tutors carousel overview, visually inspected at slide 6; bottom-right tile is explicitly labeled **05. Burgundy Rose**. Caption numbering differs from the visual tile; follow the visible tile, not the caption.
- Owner-uploaded `uimunna_20261224_090720725.mp4` — 10.1-second clip inspected at 1.0, 5.0 and 7.5 seconds. It shows a tactile, reflective, translucent pill-shaped sun/moon mode control, softly sculpted flowing light and shaded material, then a dark mode with luminous strokes and an intermediate moving thumb. Translate this as subtle glass depth, edge reflection, controlled highlight and fluid theme transitions. Do not duplicate its exact geometry or texture as a copied asset.

If links fail to open in Codex, use the confirmed palette and descriptions here, and ask the owner only for missing visual details specifically needed. The owner can attach the clip directly in Codex; do not commit the video or screenshots of the external posts unless explicitly authorized and appropriate. Links are references, not code/assets to import. The full reel timelines were not analyzed; only still frames/captions and selected clip frames were reviewed.

## 1. Selected palette

These six hex values were transcribed from the actual visible 05 tile. If the owner provides higher-resolution artwork that corrects a character, use the corrected value. The palette is the brand foundation, not a requirement that every pixel use these values.

| Swatch | Hex | Suggested role |
|---|---|---|
| Deep Wine | #1D1015 | Root dark canvas, dark mode text on light |
| Burgundy | #421B29 | Dark raised shell, softly tinted surfaces |
| Wine Rose | #702B40 | Primary dark accent, selected states on light |
| Rich Rose | #A64C61 | Surface highlights and primary light-theme accent when contrast permits |
| Dusty Rose | #D28B96 | Focus/highlight, secondary accents, dark-mode action tint |
| Rose Pearl | #F1DDE0 | Light glass foundation, dark text contrast, pale reflections |

Token names and values should be tracked centrally (existing glassTokens.css + dynamicThemeEngine.ts). Distinguish immutable brand palette from semantic tokens that adapt in light/dark:
- **Burgundy Rose Dark** (proposed default): deep wine canvas, low-luminosity gradient behind shell, translucent raised burgundy controls, pale rose text, clear accent.
- **Rose Pearl Light**: warm pale rose-pearl/light neutral foundation, deep wine text, translucent rose-tinted surfaces, wine-colored interactive accents. Neutral whites/near-blacks permitted for contrast.
- **AMOLED**: retain existing option only if visually consistent, with true dark background and rose accent; do not make every mode a separate UI system.
- Dynamic artwork palette: derive safe muted secondary tint from permitted artwork, clamp saturation/brightness, mix with Burgundy Rose so primary controls, contrast and selected states remain consistent. Smooth transition only when artwork changes; no flashing or theme randomization.

## 2. Visual language

**Soft-light premium glass**, not generic translucent cards on an over-saturated wallpaper. Build an atmosphere with a restrained large soft gradient, subtle controlled highlights, thin translucent rim, inner reflection and anchored shadow. Give the surfaces real depth with two or three levels:
- Base: broad quiet root canvas, sparse atmospheric gradients and optional subtle original fine grain if it helps.
- Navigation and reading surfaces: tinted solid/translucent material with clear separation; scrolling text must remain legible.
- Floating interactive surfaces (transport, popovers, drawers, switches): stronger optical edge, soft local highlight and restrained background blur; no full-window blur everywhere.

Use original CSS gradients and shape treatment or properly licensed/generated abstract artwork as needed. Album artwork should be real, authorized provider artwork or a neutral original fallback; don't draw generic placeholder art on every album and don't invent artists/songs. Avoid unnecessary decorative labels, badges, headings, glass boxes around all rows, neon borders, clipping and endless rounded pills. Give artwork and meaningful information priority.

Typography: strong editorial section titles (approx. 26–34 px where space supports), clear medium-weight navigation, 14–16 px primary body, 12–13 px metadata at normal desktop scaling, open spacing, tabular duration/time. Use local/platform system fonts or approved, licensed bundled fonts with language support: Kannada, Telugu, Devanagari and Tamil glyph fallback. Avoid tiny text. Use a coherent spacing scale (4, 8, 12, 16, 24, 32), radius hierarchy (controls 8–12, surfaces 16–24, pill for appropriate specific controls). Treat those numbers as initial proposals, refine through visual and usability checks.

## 3. Whole-app layout and component specification

Design for desktop first; responsive at existing supported minimum size. Preserve the native title bar and Windows window controls with accessible names, correct draggable regions, hit targets and maximize/restore. Use a clear navigation model: Home/Discover, Search, Library, Playlists/Favourites, optional radio and Settings. Retain existing functions even if navigation grouping improves. No fake profile, fake subscriptions or upgrade banners.

| Screen / feature | Desired behavior and appearance |
|---|---|
| App shell | Cohesive workspace, understated sidebar/rail, prominent useful search affordance, uncluttered central stage, stable player area. Meaningful nav states and good collapse/narrow layout. |
| Home / Discover | Editorial listening surface: continue listening, recent tracks, useful personalized mixes and genuine discovery. Selective bento hierarchy with purposeful card sizes/real art; empty/new-user view provides meaningful next actions. |
| Search | Fast, clear query, keyboard focus, live and stable result state, exact/related/variant distinctions and filters for playability. Separate genuinely playable full tracks from unavailable metadata, previews, live radio. Use short, actionable status messages when needed. No falsely clickable unavailable tracks. |
| Library / playlists | Consistent readable track row hierarchy, artwork, title/artist, duration, available actions; selection, sort/filter, add/import/create. Every action wired to real store and IPC. Scroll efficiently, no right-edge clipping. |
| Artist / album | Large useful artwork, editorial identity, real discography/track list only where provider returns it; show unavailable status and exact/variant distinction. Retain back navigation/history. |
| Player bar | Floating or anchored sculpted glass transport: current art/title/artist, seek bar, time, previous/play-pause/next, shuffle/repeat, volume, queue/lyrics actions. Place player controls where quickly reachable. Indicate buffering and errors; live radio uses non-seekable presentation. Tactile real hover/pressed feedback. |
| Full-screen Now Playing | Hero art, subdued derived backdrop, strong readable title/artist, transport, optional real spectrum and lyrics; immersive but never obscures core playback controls. |
| Queue / lyrics / EQ | Consistent side drawer/overlay, one or more only when space and workflow justify. Preserve queue reordering or existing equivalent, seek-to-lyric where supported, real 10-band DSP controls. Handle loading/no lyrics/no queue. Focus restoration and Escape. |
| Mini-player | Compact low-distraction native music controls and artwork, coherent glass edges, no clipping, existing window/keyboard behavior. |
| Settings / sources | Actual provider configuration, availability and free registration instructions, source health, privacy/scrobble opt-in, appearance profiles, audio device/preferences. Accessible theme mode switch inspired by video (reflective rounded thumb and track, sun/moon icons, smooth but interruptible movement), original design in chosen palette. |
| Empty/loading/error/blocked | Purposeful state, concise reason and action. Use skeletons sparingly; don't fake meaningful music or suppress genuine source limitations. |

If an older app screen or feature is missing above, inventory and bring it into the same system rather than removing it.

## 4. Motion & interaction

- Fast micro-interaction hover/pressed/focus: approximately 100–180ms, coherent easing, subtle contrast/light movement rather than large scaling.
- Drawer/tab/layout transition: approximately 180–280ms; animate opacity and transforms as appropriate without reflow thrashing; retain focus, keyboard and scroll state.
- Theme/palette transition: approximately 300–450ms, controlled color interpolation and sliding thumb. Dark and light backgrounds softly transform without flashing. Reflections should be responsive to state, not distracting constant animations.
- Playback artwork change: restrained crossfade; stable transport and no unnecessary list rerenders. Progress bar reflects actual audio state, not a mock timer. Smooth seeking must remain accurate.
- Use CSS transitions or existing animation dependencies; add a library only if necessary and justified. Respect `prefers-reduced-motion` and low-performance/battery mode. Stop expensive animation when hidden/minimized. Do not use custom sound effects or play music for interaction decoration.

## 5. Accessibility, responsiveness & acceptance

- Text contrast target WCAG AA (4.5:1 normal, 3:1 large text; 3:1 important UI state indicators), measured on worst representative tinted backgrounds. Keyboard focus visible and non-color-only selected/error state; use semantic controls and labels. Screen reader announcements for buffering/errors are concise and non-spammy.
- Keyboard shortcuts from previous phases remain functional (search, player, drawer, mini, glass profiles etc.; inspect actual code). Do not capture global keys while typing. Dialog focus management/Escape/back and real Windows window buttons.
- Test desktop at 1280x720, 1440x900, 1920x1080 and actual supported minimum; test native 100%, 125% and 150% Windows scale. Avoid obstruction, overflow, truncated controls and overlay collisions. Adapt nav/side drawer, not hide essential controls.
- Frontend visual fixture should cover no library, populated music library, network/provider errors, results with only metadata, buffering, active playback, long title/artist, Unicode scripts, theme changes, reduced motion and keyboard workflows. Keep fixtures out of production path.
- Capture screenshots of actual app (or clearly labeled web preview if native environment absent): dark/light Home, Search results, Library, full Now Playing, lyrics/queue, EQ/settings, Mini-player, narrow window. Inspect them at normal size. Fix clipping/contrast/inconsistent styling before reporting completion. Validate against user supplied video principles, not pixel-copying it.
- No RAM contest. Use reasonable efficient scoped blur and artwork cache. Report any observable responsiveness/stuttering; fix material problems while retaining premium appearance. Keep Balanced/Eco/Full profiles if helpful, but appearance and correct working features matter more.

A visual milestone is not done after CSS alone: new controls must work, data must be genuine, and the entire app must look like a coherent polished PulseWave product.
