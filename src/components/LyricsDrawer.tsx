import { useEffect, useRef, useState } from 'react';
import { Maximize2, Mic2, Minimize2, Minus, Plus, X } from 'lucide-react';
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
  const [focusMode, setFocusMode] = useState(false);
  const activeLineRef = useRef<HTMLParagraphElement | null>(null);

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

  useEffect(() => {
    if (open && activeIdx >= 0 && activeLineRef.current) {
      activeLineRef.current.scrollIntoView({ behavior: 'smooth', block: 'center' });
    }
  }, [activeIdx, open]);

  if (!open) return null;

  return (
    <aside
      aria-label="Lyrics panel"
      className={`pw-glass-panel flex flex-col shrink-0 overflow-hidden ${
        focusMode ? 'fixed inset-6 z-40 rounded-3xl' : 'w-80 rounded-3xl'
      }`}
    >
      <div
        className="h-13 px-4 flex items-center justify-between border-b"
        style={{ borderColor: 'var(--pw-border-subtle)' }}
      >
        <div className="flex items-center gap-2">
          <Mic2 className="w-4 h-4" style={{ color: 'var(--pw-accent)' }} />
          <span className="text-sm font-semibold">Lyrics</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={() => onChangeOffset(-250)}
            title="Lyrics earlier (-250ms)"
            aria-label="Lyrics earlier 250ms"
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <span className="text-[11px] tabular-nums px-1" style={{ color: 'var(--pw-text-muted)' }}>
            {offsetMs >= 0 ? `+${offsetMs}ms` : `${offsetMs}ms`}
          </span>
          <button
            onClick={() => onChangeOffset(250)}
            title="Lyrics later (+250ms)"
            aria-label="Lyrics later 250ms"
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            <Plus className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => setFocusMode((v) => !v)}
            aria-label={focusMode ? 'Exit focus mode' : 'Focus mode'}
            title={focusMode ? 'Exit focus mode' : 'Focus mode'}
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            {focusMode ? <Minimize2 className="w-3.5 h-3.5" /> : <Maximize2 className="w-3.5 h-3.5" />}
          </button>
          <button
            onClick={onClose}
            aria-label="Close lyrics"
            className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
            style={{ color: 'var(--pw-text-secondary)' }}
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>

      <div className={`flex-1 overflow-y-auto p-5 space-y-3 ${focusMode ? 'max-w-2xl mx-auto w-full py-10' : ''}`}>
        {loading && (
          <div className="space-y-3 py-6">
            <div className="h-4 rounded-full w-3/4 pw-glass-pill animate-pulse" />
            <div className="h-4 rounded-full w-5/6 pw-glass-pill animate-pulse" />
            <div className="h-4 rounded-full w-2/3 pw-glass-pill animate-pulse" />
          </div>
        )}

        {!loading && !lyrics && (
          <div className="text-center py-12 space-y-1.5">
            <p className="text-sm font-medium" style={{ color: 'var(--pw-text-secondary)' }}>
              Lyrics unavailable
            </p>
            <p className="text-xs" style={{ color: 'var(--pw-text-muted)' }}>
              Play a track to fetch synchronized lyrics via LRCLIB.
            </p>
          </div>
        )}

        {!loading && lyrics && lyrics.syncedLines.length > 0 && (
          <div className="space-y-3">
            {lyrics.syncedLines.map((line, i) => {
              const active = i === activeIdx;
              return (
                <p
                  key={`${line.timeMs}-${i}`}
                  ref={active ? activeLineRef : undefined}
                  className={`transition-all leading-relaxed ${
                    focusMode ? 'text-2xl' : 'text-[15px]'
                  } ${active ? 'font-bold scale-[1.01]' : 'opacity-55 font-medium'}`}
                  style={{
                    color: active ? 'var(--pw-accent)' : 'var(--pw-text-primary)',
                  }}
                >
                  {line.text}
                </p>
              );
            })}
          </div>
        )}

        {!loading && lyrics && lyrics.syncedLines.length === 0 && lyrics.plainText && (
          <pre
            className={`whitespace-pre-wrap font-sans leading-relaxed ${
              focusMode ? 'text-lg' : 'text-sm'
            }`}
            style={{ color: 'var(--pw-text-primary)' }}
          >
            {lyrics.plainText}
          </pre>
        )}

        {!loading && lyrics && lyrics.syncedLines.length === 0 && !lyrics.plainText && (
          <p className="text-xs text-center py-10" style={{ color: 'var(--pw-text-muted)' }}>
            No synchronized or plain lyrics found for this recording.
          </p>
        )}
      </div>
    </aside>
  );
}
