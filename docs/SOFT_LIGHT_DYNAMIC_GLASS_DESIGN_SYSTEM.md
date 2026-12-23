# Soft Light Dynamic Glass Design System — PulseWave 2.0.0-alpha.1

## 1. Visual Philosophy
PulseWave replaces dark generic dashboard styling with **Soft Light Dynamic Glass**: a pearl-white ambient canvas layered with warm pastel diffusion, frosted translucent chrome, deep graphite typography for crisp WCAG AA readability, and subtle album-art-driven accent interpolation.

## 2. Core Color Tokens (`src/styles/glassTokens.css`)

| Token | Value (Default) | Role |
| --- | --- | --- |
| `--pw-bg-pearl` | `#F7F7FB` | Primary pearl canvas |
| `--pw-ambient-1` | `#DCD2F3` | Soft Lavender top-left ambient wash |
| `--pw-ambient-2` | `#DCEAF7` | Ice Blue top-right ambient wash |
| `--pw-ambient-3` | `#F5D5CB` | Soft Peach bottom ambient wash |
| `--pw-text-primary` | `#302B40` | Deep Graphite headings & track titles |
| `--pw-text-secondary` | `#544E68` | Artist names, subtitles, metadata |
| `--pw-text-muted` | `#76708A` | Timestamps, secondary labels |
| `--pw-accent` | `#6B5CE7` | Primary interactive accent & active play button |
| `--pw-accent-secondary` | `#4C8CE6` | Secondary gradient & spectrum accent |

## 3. Surface Hierarchy & Performance Guardrails
- **`.pw-glass-panel`**: Used strictly for shell chrome (`Sidebar`, `TitleBar`, `main`, side drawers). Uses `backdrop-filter: blur(var(--pw-glass-blur)) saturate(145%)` with `1px solid rgba(255,255,255,0.88)` and `inset 0 1px 0 rgba(255,255,255,0.94)`.
- **`.pw-glass-dock`**: Floating rounded (`22px`) `PlayerBar` dock.
- **`.pw-glass-card`**: Lightweight translucent cards (`rgba(255,255,255,0.66)`) **without** per-card `backdrop-filter`, ensuring smooth 60fps scrolling across large track lists.
- **Low-Performance / Battery-Saver Fallback (`[data-low-perf="true"]`)**: Disables `backdrop-filter` blur (`0px`) while preserving the pearl + pastel visual identity.
- **Optional Themes**: `soft-light-glass` (default), `light`, `dark`, `amoled`.
