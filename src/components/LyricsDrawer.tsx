import { Mic2, Minus, Plus, X } from 'lucide-react';
import type { LyricsResult } from '../types/music';

interface LyricsDrawerProps {
  open: boolean;
  loading: boolean;
  lyrics: LyricsResult | null;
  positionMs: number;
  offsetMs: number;
  onChangeOffset: (delta: number) => void;
  onClose: () => void;
}

export function LyricsDrawer({
  open,
  loading,
  lyrics,
  positionMs,
  offsetMs,
  onChangeOffset,
  onClose,
}: LyricsDrawerProps) {
  if (!open) return null;

  const effectivePos = Math.max(0, positionMs + offsetMs);
  let activeIdx = -1;
  if (lyrics?.syncedLines.length) {
    for (let i = 0; i < lyrics.syncedLines.length; i++) {
      if (lyrics.syncedLines[i].timeMs <= effectivePos) {
        activeIdx = i;
      } else {
        break;
      }
    }
  }

  return (
    <aside className="w-80 bg-zinc-950 border-l border-zinc-800/80 flex flex-col shrink-0">
      <div className="h-14 px-4 flex items-center justify-between border-b border-zinc-800/60">
        <div className="flex items-center gap-2">
          <Mic2 className="w-4 h-4 text-emerald-400" />
          <span className="text-sm font-semibold">Lyrics</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={() => onChangeOffset(-250)}
            title="Sync -250ms"
            className="p-1 rounded text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <span className="text-[10px] text-zinc-400 tabular-nums w-12 text-center">
            {offsetMs >= 0 ? `+${offsetMs}ms` : `${offsetMs}ms`}
          </span>
          <button
            onClick={() => onChangeOffset(250)}
            title="Sync +250ms"
            className="p-1 rounded text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
          >
            <Plus className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={onClose}
            aria-label="Close lyrics"
            className="p-1 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 ml-1"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4">
        {loading ? (
          <div className="space-y-3 animate-pulse">
            {Array.from({ length: 8 }).map((_, i) => (
              <div key={i} className="h-4 bg-zinc-800/70 rounded w-3/4" />
            ))}
          </div>
        ) : !lyrics ? (
          <p className="text-xs text-zinc-500 text-center py-8">
            Play a track to load synced or plain lyrics from LRCLIB.
          </p>
        ) : lyrics.syncedLines.length > 0 ? (
          <div className="space-y-3">
            {lyrics.syncedLines.map((line, i) => (
              <p
                key={`${line.timeMs}-${i}`}
                className={`text-sm transition-colors leading-relaxed ${
                  i === activeIdx
                    ? 'text-emerald-400 font-semibold'
                    : i < activeIdx
                      ? 'text-zinc-500'
                      : 'text-zinc-300'
                }`}
              >
                {line.text}
              </p>
            ))}
            <div className="pt-4 text-[10px] text-zinc-600">Source: {lyrics.provider}</div>
          </div>
        ) : lyrics.plainText ? (
          <div className="whitespace-pre-wrap text-sm text-zinc-300 leading-relaxed">
            {lyrics.plainText}
            <div className="pt-4 text-[10px] text-zinc-600">Source: {lyrics.provider}</div>
          </div>
        ) : (
          <p className="text-xs text-zinc-500 text-center py-8">
            No lyrics available for "{lyrics.trackTitle}".
          </p>
        )}
      </div>
    </aside>
  );
}
