import type { AppPreferences } from '../types/music';

export interface DynamicPalette {
  primaryAccent: string;
  secondaryAccent: string;
  ambient1: string;
  ambient2: string;
  ambient3: string;
  glassTint: string;
  progressColor: string;
  activeNav: string;
  buttonHighlight: string;
}

export const DEFAULT_SOFT_LIGHT_PALETTE: DynamicPalette = {
  primaryAccent: '#702B40',
  secondaryAccent: '#A64C61',
  ambient1: '#F1DDE0',
  ambient2: '#F8E9EC',
  ambient3: '#EACBD1',
  glassTint: 'rgba(255, 255, 255, 0.72)',
  progressColor: '#702B40',
  activeNav: 'rgba(210, 139, 150, 0.24)',
  buttonHighlight: 'rgba(112, 43, 64, 0.14)',
};

function clamp(v: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, v));
}

function rgbToHex(r: number, g: number, b: number): string {
  const toHex = (n: number) => clamp(Math.round(n), 0, 255).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
}

/**
 * Samples artwork for subdued ambient tinting. Brand controls remain Burgundy Rose
 * so changing albums never changes the visual identity or text contrast.
 */
function buildPaletteFromRgb(r: number, g: number, b: number, r2: number, g2: number, b2: number): DynamicPalette {
  // Mix artwork colors strongly toward Rose Pearl and clamp the secondary tint.
  const mixPearl = (c: number, target: number, w = 0.82) => c * (1 - w) + target * w;
  const amb1 = rgbToHex(mixPearl(r, 247), mixPearl(g, 247), mixPearl(b, 251));
  const amb2 = rgbToHex(mixPearl(r2, 248), mixPearl(g2, 233), mixPearl(b2, 237));
  const amb3 = rgbToHex(mixPearl((r + r2) / 2, 234), mixPearl((g + g2) / 2, 203), mixPearl((b + b2) / 2, 210));
  const secondary = rgbToHex(
    clamp(166 * 0.72 + r2 * 0.28, 120, 190),
    clamp(76 * 0.72 + g2 * 0.28, 58, 125),
    clamp(97 * 0.72 + b2 * 0.28, 72, 145),
  );

  return {
    primaryAccent: '#702B40',
    secondaryAccent: secondary,
    ambient1: amb1,
    ambient2: amb2,
    ambient3: amb3,
    glassTint: `rgba(${Math.round(mixPearl(r, 255, 0.94))}, ${Math.round(mixPearl(g, 255, 0.94))}, ${Math.round(mixPearl(b, 255, 0.94))}, 0.76)`,
    progressColor: '#702B40',
    activeNav: 'rgba(210, 139, 150, 0.24)',
    buttonHighlight: 'rgba(112, 43, 64, 0.14)',
  };
}

class DynamicThemeEngineClass {
  private cache = new Map<string, DynamicPalette>();
  private currentKey: string | null = null;

  public async extractPalette(src: string | null): Promise<DynamicPalette> {
    if (!src) return DEFAULT_SOFT_LIGHT_PALETTE;
    const cached = this.cache.get(src);
    if (cached) return cached;

    try {
      const palette = await this.sampleImage(src);
      if (this.cache.size >= 100) {
        const firstKey = this.cache.keys().next().value;
        if (firstKey !== undefined) this.cache.delete(firstKey);
      }
      this.cache.set(src, palette);
      return palette;
    } catch {
      return DEFAULT_SOFT_LIGHT_PALETTE;
    }
  }

  private sampleImage(src: string): Promise<DynamicPalette> {
    return new Promise((resolve) => {
      if (typeof Image === 'undefined' || typeof document === 'undefined') {
        resolve(DEFAULT_SOFT_LIGHT_PALETTE);
        return;
      }
      const img = new Image();
      img.crossOrigin = 'anonymous';
      const timer = window.setTimeout(() => resolve(DEFAULT_SOFT_LIGHT_PALETTE), 2000);
      img.onload = () => {
        window.clearTimeout(timer);
        try {
          const canvas = document.createElement('canvas');
          canvas.width = 32;
          canvas.height = 32;
          const ctx = canvas.getContext('2d', { willReadFrequently: true });
          if (!ctx) {
            resolve(DEFAULT_SOFT_LIGHT_PALETTE);
            return;
          }
          ctx.drawImage(img, 0, 0, 32, 32);
          const data = ctx.getImageData(0, 0, 32, 32).data;
          let r1 = 0, g1 = 0, b1 = 0, c1 = 0;
          let r2 = 0, g2 = 0, b2 = 0, c2 = 0;

          for (let i = 0; i < data.length; i += 4) {
            const r = data[i];
            const g = data[i + 1];
            const b = data[i + 2];
            const max = Math.max(r, g, b);
            const min = Math.min(r, g, b);
            const sat = max === 0 ? 0 : (max - min) / max;
            if (sat < 0.12 || max < 25) continue; // skip grays/blacks
            if (i < data.length / 2) {
              r1 += r; g1 += g; b1 += b; c1++;
            } else {
              r2 += r; g2 += g; b2 += b; c2++;
            }
          }
          if (c1 === 0 && c2 === 0) {
            resolve(DEFAULT_SOFT_LIGHT_PALETTE);
            return;
          }
          const avgR1 = c1 > 0 ? r1 / c1 : r2 / c2;
          const avgG1 = c1 > 0 ? g1 / c1 : g2 / c2;
          const avgB1 = c1 > 0 ? b1 / c1 : b2 / c2;
          const avgR2 = c2 > 0 ? r2 / c2 : avgR1;
          const avgG2 = c2 > 0 ? g2 / c2 : avgG1;
          const avgB2 = c2 > 0 ? b2 / c2 : avgB1;
          resolve(buildPaletteFromRgb(avgR1, avgG1, avgB1, avgR2, avgG2, avgB2));
        } catch {
          resolve(DEFAULT_SOFT_LIGHT_PALETTE);
        }
      };
      img.onerror = () => {
        window.clearTimeout(timer);
        resolve(DEFAULT_SOFT_LIGHT_PALETTE);
      };
      img.src = src;
    });
  }

  public applyAppearance(palette: DynamicPalette, prefs: AppPreferences): void {
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    const theme = prefs.theme || 'soft-light-glass';
    const isDark = theme === 'dark' || theme === 'amoled';
    const active = prefs.dynamicColors ? palette : DEFAULT_SOFT_LIGHT_PALETTE;

    root.setAttribute('data-theme', theme);
    const lowPerf = prefs.lowPerformanceMode || prefs.batterySaver || prefs.glassProfile === 'eco';
    const profile = lowPerf ? 'eco' : (prefs.glassProfile || 'balanced');
    root.setAttribute('data-glass-profile', profile);
    root.setAttribute('data-low-perf', lowPerf ? 'true' : 'false');
    const reducedMotion =
      prefs.animationIntensity === 'reduced' ||
      prefs.animationIntensity === 'off' ||
      prefs.batterySaver;
    root.setAttribute('data-reduced-motion', reducedMotion ? 'true' : 'false');

    const maxBlur = profile === 'full' ? 18 : profile === 'balanced' ? 10 : 0;
    const blurPx = lowPerf ? 0 : Math.round(clamp(prefs.glassIntensity, 0, 1) * maxBlur);
    const alpha = clamp(prefs.transparency, 0.45, 0.96);

    root.style.setProperty('--pw-accent', isDark ? '#D28B96' : '#702B40');
    root.style.setProperty('--pw-accent-secondary', isDark ? '#A64C61' : active.secondaryAccent);
    root.style.setProperty('--pw-on-accent', isDark ? '#1D1015' : '#FFFFFF');
    if (isDark) {
      root.style.setProperty('--pw-ambient-1', theme === 'amoled' ? '#211017' : '#421B29');
      root.style.setProperty('--pw-ambient-2', theme === 'amoled' ? '#120A0E' : '#321923');
      root.style.setProperty('--pw-ambient-3', theme === 'amoled' ? '#2E1420' : '#542637');
      root.style.setProperty('--pw-nav-active', 'rgba(210, 139, 150, 0.18)');
      root.style.setProperty('--pw-button-highlight', 'rgba(210, 139, 150, 0.18)');
    } else {
      root.style.setProperty('--pw-ambient-1', active.ambient1);
      root.style.setProperty('--pw-ambient-2', active.ambient2);
      root.style.setProperty('--pw-ambient-3', active.ambient3);
      root.style.setProperty('--pw-nav-active', active.activeNav);
      root.style.setProperty('--pw-button-highlight', active.buttonHighlight);
    }
    root.style.setProperty('--pw-progress-fill', isDark ? '#D28B96' : '#702B40');
    root.style.setProperty('--pw-glass-blur', `${blurPx}px`);
    root.style.setProperty('--pw-glass-alpha', `${alpha}`);

    const motionMs =
      prefs.animationIntensity === 'off'
        ? '0ms'
        : prefs.animationIntensity === 'reduced' || prefs.batterySaver
          ? '120ms'
          : prefs.animationIntensity === 'full'
            ? '380ms'
            : '240ms';
    root.style.setProperty('--pw-motion-duration', motionMs);
  }

  public async updateForTrack(artworkSrc: string | null, prefs: AppPreferences): Promise<DynamicPalette> {
    const key = `${artworkSrc ?? 'default'}::${prefs.dynamicColors}`;
    if (this.currentKey === key && !prefs.dynamicColors) {
      this.applyAppearance(DEFAULT_SOFT_LIGHT_PALETTE, prefs);
      return DEFAULT_SOFT_LIGHT_PALETTE;
    }
    this.currentKey = key;
    const palette = prefs.dynamicColors
      ? await this.extractPalette(artworkSrc)
      : DEFAULT_SOFT_LIGHT_PALETTE;
    if (this.currentKey === key) this.applyAppearance(palette, prefs);
    return palette;
  }

  public getCacheSize(): number {
    return this.cache.size;
  }
}

export const DynamicThemeEngine = new DynamicThemeEngineClass();
