# Dynamic Theme Engine — PulseWave 2.0.0-alpha.1

**Implementation:** `src/services/dynamicThemeEngine.ts` (`DynamicThemeEngine`)

## 1. How It Works
- **Event-Driven Extraction (Zero Per-Frame Loops):** Runs only when `playback.currentTrack?.artworkPath` or `AppPreferences` changes—never in a `requestAnimationFrame` loop.
- **Offscreen `32x32` Canvas Sampling:** Draws authorized track artwork onto a tiny `32x32` offscreen canvas, filters low-saturation/near-black pixels, clusters primary and secondary hues, and computes:
  - Soft pastel `ambient1`, `ambient2`, `ambient3` (blended 72–78% toward Pearl `#F7F7FB` so sudden full-screen harsh color shifts never occur).
  - WCAG-readable `primaryAccent`, `secondaryAccent`, `progressColor`, `activeNav`, and `buttonHighlight`.
- **LRU Palette Cache:** Stores up to 100 extracted palettes keyed by `artworkSrc`, eliminating redundant image decoding on repeat plays.
- **User Controls:** Respects `dynamicColors`, `glassIntensity` (0–26px blur), `transparency`, `animationIntensity`, `batterySaver`, and `lowPerformanceMode`.
