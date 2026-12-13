import { Sliders, X } from 'lucide-react';
import type { EqConfig } from '../types/music';

const BAND_LABELS = ['32', '64', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];
const PRESETS = ['Flat', 'Bass Boost', 'Vocal', 'Electronic', 'Acoustic', 'Late Night'];

interface EqPanelProps {
  open: boolean;
  config: EqConfig;
  onClose: () => void;
  onChange: (next: EqConfig) => void;
  onSelectPreset: (preset: string) => void;
}

export function EqPanel({ open, config, onClose, onChange, onSelectPreset }: EqPanelProps) {
  if (!open) return null;

  return (
    <aside className="w-80 bg-zinc-950 border-l border-zinc-800/80 flex flex-col shrink-0">
      <div className="h-14 px-4 flex items-center justify-between border-b border-zinc-800/60">
        <div className="flex items-center gap-2">
          <Sliders className="w-4 h-4 text-emerald-400" />
          <span className="text-sm font-semibold">Audio DSP &amp; Equalizer</span>
        </div>
        <button
          onClick={onClose}
          aria-label="Close equalizer"
          className="p-1 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-5 text-xs">
        <div className="flex items-center justify-between">
          <span className="font-medium text-zinc-200">Enable 10-Band EQ</span>
          <input
            type="checkbox"
            checked={config.enabled}
            onChange={(e) => onChange({ ...config, enabled: e.target.checked })}
            className="accent-emerald-500 w-4 h-4"
          />
        </div>

        <div>
          <label className="block text-zinc-400 mb-1.5">Preset</label>
          <div className="grid grid-cols-3 gap-1.5">
            {PRESETS.map((p) => (
              <button
                key={p}
                onClick={() => onSelectPreset(p)}
                className={`px-2 py-1.5 rounded-md font-medium border transition-colors ${
                  config.preset === p
                    ? 'bg-emerald-500/20 border-emerald-500 text-emerald-300'
                    : 'bg-zinc-900 border-zinc-800 text-zinc-400 hover:text-zinc-200'
                }`}
              >
                {p}
              </button>
            ))}
          </div>
        </div>

        <div>
          <div className="flex justify-between text-zinc-400 mb-1">
            <span>Preamp</span>
            <span className="tabular-nums">{config.preampDb.toFixed(1)} dB</span>
          </div>
          <input
            type="range"
            min={-12}
            max={12}
            step={0.5}
            value={config.preampDb}
            onChange={(e) => onChange({ ...config, preampDb: Number(e.target.value) })}
            className="w-full accent-emerald-400"
          />
        </div>

        <div>
          <div className="flex justify-between text-zinc-400 mb-1">
            <span>Bass Boost</span>
            <span className="tabular-nums">+{config.bassBoostDb.toFixed(1)} dB</span>
          </div>
          <input
            type="range"
            min={0}
            max={12}
            step={0.5}
            value={config.bassBoostDb}
            onChange={(e) => onChange({ ...config, bassBoostDb: Number(e.target.value) })}
            className="w-full accent-emerald-400"
          />
        </div>

        <div className="space-y-2">
          <span className="block text-zinc-400">10-Band Gain (-12 to +12 dB)</span>
          <div className="grid grid-cols-5 gap-2">
            {BAND_LABELS.map((label, idx) => (
              <div key={label} className="flex flex-col items-center gap-1">
                <input
                  type="range"
                  min={-12}
                  max={12}
                  step={0.5}
                  value={config.bandsDb[idx] ?? 0}
                  onChange={(e) => {
                    const next = [...config.bandsDb];
                    next[idx] = Number(e.target.value);
                    onChange({ ...config, preset: 'Custom', bandsDb: next });
                  }}
                  aria-label={`${label} Hz`}
                  className="w-full accent-emerald-400"
                />
                <span className="text-[10px] text-zinc-500">{label}</span>
              </div>
            ))}
          </div>
        </div>

        <div className="flex items-center justify-between pt-2 border-t border-zinc-800/70">
          <span className="font-medium text-zinc-200">Volume Normalization</span>
          <input
            type="checkbox"
            checked={config.normalizeVolume}
            onChange={(e) => onChange({ ...config, normalizeVolume: e.target.checked })}
            className="accent-emerald-500 w-4 h-4"
          />
        </div>

        <div>
          <div className="flex justify-between text-zinc-400 mb-1">
            <span>Playback Speed</span>
            <span className="tabular-nums">{config.playbackSpeed.toFixed(2)}x</span>
          </div>
          <input
            type="range"
            min={0.5}
            max={2.0}
            step={0.05}
            value={config.playbackSpeed}
            onChange={(e) => onChange({ ...config, playbackSpeed: Number(e.target.value) })}
            className="w-full accent-emerald-400"
          />
        </div>
      </div>
    </aside>
  );
}
