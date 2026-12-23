import { useState } from 'react';
import { Minus, Square, Copy, X, Search, Sparkles, Sun, Moon } from 'lucide-react';
import { isTauriRuntime, musicApi } from '../services/api';
import type { AppPreferences } from '../types/music';

interface Props {
  searchQuery: string;
  onSearchChange: (q: string) => void;
  onFocusSearch: () => void;
  prefs: AppPreferences;
  onCycleTheme: () => void;
  onOpenFolder: () => void;
}

export function TitleBar({
  searchQuery,
  onSearchChange,
  onFocusSearch,
  prefs,
  onCycleTheme,
  onOpenFolder,
}: Props) {
  const [maximized, setMaximized] = useState(false);

  const handleMinimize = () => {
    if (isTauriRuntime()) void musicApi.windowMinimize();
  };

  const handleToggleMaximize = async () => {
    if (isTauriRuntime()) {
      const next = await musicApi.windowToggleMaximize();
      setMaximized(next);
    }
  };

  const handleClose = () => {
    if (isTauriRuntime()) void musicApi.windowClose();
  };

  const themeLabel =
    prefs.theme === 'soft-light-glass'
      ? 'Soft Glass'
      : prefs.theme === 'light'
        ? 'Light'
        : prefs.theme === 'amoled'
          ? 'AMOLED'
          : 'Dark';

  return (
    <header
      data-tauri-drag-region
      className="h-12 px-3 flex items-center justify-between gap-3 select-none shrink-0 z-30"
    >
      {/* Brand mark */}
      <div data-tauri-drag-region className="flex items-center gap-2.5 pl-1 min-w-[170px]">
        <div
          className="w-7 h-7 rounded-xl flex items-center justify-center shadow-sm"
          style={{
            background: 'linear-gradient(135deg, var(--pw-accent), var(--pw-accent-secondary))',
          }}
        >
          <svg
            viewBox="0 0 24 24"
            className="w-4 h-4 text-white"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.2"
            strokeLinecap="round"
            aria-hidden="true"
          >
            <path d="M4 14v-4" />
            <path d="M8 17V7" />
            <path d="M12 19V5" />
            <path d="M16 15V9" />
            <path d="M20 13v-2" />
          </svg>
        </div>
        <div data-tauri-drag-region className="leading-tight">
          <div className="text-[13px] font-bold tracking-tight">PulseWave</div>
          <div className="text-[10px] font-medium" style={{ color: 'var(--pw-text-muted)' }}>
            2.0 Alpha · Glass
          </div>
        </div>
      </div>

      {/* Global Search Pill */}
      <div className="flex-1 max-w-xl">
        <div className="pw-glass-panel rounded-full h-9 px-3.5 flex items-center gap-2">
          <Search className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--pw-text-muted)' }} />
          <input
            type="search"
            value={searchQuery}
            onFocus={onFocusSearch}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Search local songs, artists, Kannada / Telugu / Hindi / Tamil, Audius, Radio..."
            aria-label="Global music search"
            className="w-full bg-transparent text-[13px] outline-none placeholder:opacity-65"
            style={{ color: 'var(--pw-text-primary)' }}
          />
        </div>
      </div>

      {/* Quick Actions + Custom Windows Controls */}
      <div className="flex items-center gap-1.5">
        <button
          onClick={onCycleTheme}
          title="Switch appearance theme"
          aria-label={`Current theme ${themeLabel}. Click to cycle theme`}
          className="pw-glass-pill pw-focus-ring h-8 px-2.5 rounded-full text-xs font-medium flex items-center gap-1.5 hover:opacity-90 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          {prefs.theme === 'dark' || prefs.theme === 'amoled' ? (
            <Moon className="w-3.5 h-3.5" />
          ) : (
            <Sun className="w-3.5 h-3.5" />
          )}
          <span className="hidden md:inline">{themeLabel}</span>
        </button>

        <button
          onClick={onOpenFolder}
          className="pw-btn-primary pw-focus-ring h-8 px-3 rounded-full text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
        >
          <Sparkles className="w-3.5 h-3.5" />
          <span className="hidden sm:inline">Add Folder</span>
        </button>

        <div className="w-px h-4 mx-1" style={{ background: 'var(--pw-border-subtle)' }} />

        <button
          onClick={handleMinimize}
          aria-label="Minimize window"
          title="Minimize"
          className="pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          onClick={handleToggleMaximize}
          aria-label={maximized ? 'Restore window' : 'Maximize window'}
          title={maximized ? 'Restore' : 'Maximize'}
          className="pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          {maximized ? <Copy className="w-3 h-3" /> : <Square className="w-3 h-3" />}
        </button>
        <button
          onClick={handleClose}
          aria-label="Close window"
          title="Close"
          className="pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center hover:bg-rose-500 hover:text-white cursor-pointer transition-colors"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
