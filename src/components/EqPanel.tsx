import { RotateCcw, Sliders, X } from 'lucide-react';
import type { EqConfig } from '../types/music';

const BAND_LABELS = ['32', '64', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];
const PRESETS = ['Flat', 'Bass Boost', 'Vocal', 'Electronic', 'Acoustic', 'Late Night'];

interface EqPanelProps {
  open: boolean;
  config: EqConfig;
  spectrum?: number[];
  onClose: () => void;
  onChange: (next: EqConfig) => void;
  onSelectPreset: (preset: string) => void;
}

export function EqPanel({
  open,
  config,
  spectrum = [],
  onClose,
  onChange,
  onSelectPreset,
}: EqPanelProps) {
  if (!open) return null;

  const handleReset = () => {
    onChange({
      ...config,
      enabled: true,
      preset: 'Flat',
      preampDb: 0,
      bassBoostDb: 0,
      bandsDb: new Array(10).fill(0),
      playbackSpeed: 1.0,
      balance: 0,
      mono: false,
      crossfadeMs: 0,
    });
  };

  return (
    <aside
      aria-label="Audio DSP and Equalizer"
      className="pw-glass-panel rounded-3xl w-80 flex flex-col shrink-0 overflow-hidden"
    >
      <div
        className="h-13 px-4 flex items-center justify-between border-b"
        style={{ borderColor: 'var(--pw-border-subtle)' }}
      >
        <div className="flex items-center gap-2">
          <Sliders className="w-4 h-4" style={{ color: 'var(--pw-accent)' }} />
          <span className="text-sm font-semibold">Audio DSP &amp; EQ</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={handleReset}
            title="Reset equalizer"
            aria-label="Reset equalizer"
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={onClose}
            aria-label="Close equalizer"
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4 text-xs">
        {/* Subtle Real-Time Spectrum */}
        <div
          className="pw-glass-card rounded-2xl p-3 h-16 flex items-end justify-between gap-1"
          aria-hidden="true"
        >
          {(spectrum.length ? spectrum : new Array(16).fill(8)).slice(0, 16).map((val, idx) => (
            <div
              key={idx}
              className="flex-1 rounded-full transition-all duration-100"
              style={{
                height: `${Math.max(10, Math.min(100, (val / 255) * 100))}%`,
                background: 'linear-gradient(180deg, var(--pw-accent), var(--pw-accent-secondary))',
                opacity: 0.78,
              }}
            />
          ))}
        </div>

        <div className="flex items-center justify-between">
          <span className="font-semibold">Enable 10-Band EQ</span>
          <input
            type="checkbox"
            aria-label="Enable 10-Band EQ"
            checked={config.enabled}
            onChange={(e) => onChange({ ...config, enabled: e.target.checked })}
            className="pw-slider w-4 h-4"
          />
        </div>

        <div>
          <div className="text-[11px] font-semibold uppercase tracking-wider mb-2" style={{ color: 'var(--pw-text-muted)' }}>
            Presets
          </div>
          <div className="grid grid-cols-3 gap-1.5">
            {PRESETS.map((p) => {
              const active = config.preset === p;
              return (
                <button
                  key={p}
                  onClick={() => onSelectPreset(p)}
                  className="pw-focus-ring px-2 py-1.5 rounded-xl text-[11px] font-medium cursor-pointer transition-all"
                  style={{
                    background: active ? 'var(--pw-accent)' : 'var(--pw-surface-pill)',
                    color: active ? 'var(--pw-on-accent)' : 'var(--pw-text-secondary)',
                  }}
                >
                  {p}
                </button>
              );
            })}
          </div>
        </div>

        <div className="space-y-2.5 pt-1">
          <label className="flex items-center justify-between">
            <span>Preamp ({config.preampDb.toFixed(1)} dB)</span>
            <input
              type="range"
              min={-12}
              max={12}
              step={0.5}
              value={config.preampDb}
              onChange={(e) => onChange({ ...config, preampDb: Number(e.target.value) })}
              className="pw-slider w-32"
            />
          </label>
          <label className="flex items-center justify-between">
            <span>Bass Boost ({config.bassBoostDb.toFixed(1)} dB)</span>
            <input
              type="range"
              min={0}
              max={12}
              step={0.5}
              value={config.bassBoostDb}
              onChange={(e) => onChange({ ...config, bassBoostDb: Number(e.target.value) })}
              className="pw-slider w-32"
            />
          </label>
          <label className="flex items-center justify-between">
            <span>Speed ({config.playbackSpeed.toFixed(2)}x)</span>
            <input
              type="range"
              min={0.5}
              max={1.5}
              step={0.05}
              value={config.playbackSpeed}
              onChange={(e) => onChange({ ...config, playbackSpeed: Number(e.target.value) })}
              className="pw-slider w-32"
            />
          </label>
          <label className="flex items-center justify-between">
            <span>
              Balance (
              {Math.abs(config.balance) < 0.05
                ? 'Center'
                : config.balance < 0
                  ? `L ${Math.round(Math.abs(config.balance) * 100)}%`
                  : `R ${Math.round(config.balance * 100)}%`}
              )
            </span>
            <input
              type="range"
              min={-1}
              max={1}
              step={0.05}
              value={config.balance}
              onChange={(e) => onChange({ ...config, balance: Number(e.target.value) })}
              className="pw-slider w-32"
            />
          </label>
          <label className="flex items-center justify-between">
            <span>Fade-In ({config.crossfadeMs} ms)</span>
            <input
              type="range"
              min={0}
              max={4000}
              step={250}
              value={config.crossfadeMs}
              onChange={(e) => onChange({ ...config, crossfadeMs: Number(e.target.value) })}
              className="pw-slider w-32"
            />
          </label>
          <label className="flex items-center justify-between pt-0.5">
            <span>Mono Downmix</span>
            <input
              type="checkbox"
              checked={config.mono}
              onChange={(e) => onChange({ ...config, mono: e.target.checked })}
              className="pw-slider w-4 h-4"
            />
          </label>
          <label className="flex items-center justify-between">
            <span>Normalize / Clip Guard</span>
            <input
              type="checkbox"
              checked={config.normalizeVolume}
              onChange={(e) => onChange({ ...config, normalizeVolume: e.target.checked })}
              className="pw-slider w-4 h-4"
            />
          </label>
        </div>

        <div className="space-y-1.5 pt-2 border-t" style={{ borderColor: 'var(--pw-border-subtle)' }}>
          <div className="text-[11px] font-semibold uppercase tracking-wider mb-1" style={{ color: 'var(--pw-text-muted)' }}>
            10-Band Equalizer
          </div>
          {BAND_LABELS.map((label, i) => (
            <label key={label} className="flex items-center gap-2">
              <span className="w-8 text-[11px] tabular-nums" style={{ color: 'var(--pw-text-muted)' }}>
                {label}
              </span>
              <input
                type="range"
                min={-12}
                max={12}
                step={0.5}
                value={config.bandsDb[i] ?? 0}
                onChange={(e) => {
                  const next = [...config.bandsDb];
                  next[i] = Number(e.target.value);
                  onChange({ ...config, preset: 'Custom', bandsDb: next });
                }}
                className="pw-slider flex-1"
              />
              <span className="w-10 text-right text-[11px] tabular-nums" style={{ color: 'var(--pw-text-secondary)' }}>
                {(config.bandsDb[i] ?? 0).toFixed(1)}
              </span>
            </label>
          ))}
        </div>
      </div>
    </aside>
  );
}
