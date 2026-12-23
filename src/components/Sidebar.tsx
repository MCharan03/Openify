import {
  BarChart3,
  Clock,
  Compass,
  Heart,
  Home,
  Library,
  ListMusic,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Search,
  Settings,
} from 'lucide-react';
import type { Playlist } from '../types/music';

export type NavSection =
  | { kind: 'home' }
  | { kind: 'explore' }
  | { kind: 'search' }
  | { kind: 'library' }
  | { kind: 'recent' }
  | { kind: 'liked' }
  | { kind: 'stats' }
  | { kind: 'settings' }
  | { kind: 'playlist'; id: number; name: string }
  | { kind: 'album'; album: string; artist: string }
  | { kind: 'artist'; artist: string }
  | { kind: 'remote_artist'; userId: string; name: string };

interface SidebarProps {
  collapsed: boolean;
  onToggleCollapse: () => void;
  active: NavSection;
  onNavigate: (nav: NavSection) => void;
  playlists: Playlist[];
  onCreatePlaylist: () => void;
}

export function Sidebar({
  collapsed,
  onToggleCollapse,
  active,
  onNavigate,
  playlists,
  onCreatePlaylist,
}: SidebarProps) {
  const navItems: { kind: NavSection['kind']; label: string; icon: typeof Home }[] = [
    { kind: 'home', label: 'Home', icon: Home },
    { kind: 'explore', label: 'Explore', icon: Compass },
    { kind: 'search', label: 'Search', icon: Search },
    { kind: 'library', label: 'Your Library', icon: Library },
    { kind: 'recent', label: 'Recently Played', icon: Clock },
    { kind: 'liked', label: 'Liked Songs', icon: Heart },
    { kind: 'stats', label: 'Listening Stats', icon: BarChart3 },
  ];

  return (
    <aside
      aria-label="Primary navigation"
      className={`pw-glass-panel rounded-3xl flex flex-col shrink-0 transition-all duration-300 ${
        collapsed ? 'w-[68px]' : 'w-60'
      }`}
    >
      <div className="px-3 pt-3 pb-2 flex items-center justify-between">
        {!collapsed && (
          <span
            className="text-[11px] font-semibold uppercase tracking-wider px-2"
            style={{ color: 'var(--pw-text-muted)' }}
          >
            Discover
          </span>
        )}
        <button
          onClick={onToggleCollapse}
          aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          title={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer ml-auto"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          {collapsed ? <PanelLeftOpen className="w-4 h-4" /> : <PanelLeftClose className="w-4 h-4" />}
        </button>
      </div>

      <nav className="px-2 space-y-1">
        {navItems.map((item) => {
          const Icon = item.icon;
          const isActive = active.kind === item.kind;
          return (
            <button
              key={item.kind}
              onClick={() => onNavigate({ kind: item.kind } as NavSection)}
              aria-current={isActive ? 'page' : undefined}
              className="pw-focus-ring w-full flex items-center gap-3 px-3 py-2 rounded-2xl text-[13px] font-medium transition-all cursor-pointer"
              style={{
                background: isActive ? 'var(--pw-nav-active)' : 'transparent',
                color: isActive ? 'var(--pw-text-primary)' : 'var(--pw-text-secondary)',
                fontWeight: isActive ? 600 : 500,
              }}
              title={collapsed ? item.label : undefined}
            >
              <Icon
                className="w-4 h-4 shrink-0"
                style={{ color: isActive ? 'var(--pw-accent)' : 'var(--pw-text-secondary)' }}
              />
              {!collapsed && <span className="truncate">{item.label}</span>}
            </button>
          );
        })}
      </nav>

      <div className="mt-4 pt-3 mx-3 border-t flex items-center justify-between" style={{ borderColor: 'var(--pw-border-subtle)' }}>
        {!collapsed && (
          <span
            className="text-[11px] font-semibold uppercase tracking-wider"
            style={{ color: 'var(--pw-text-muted)' }}
          >
            Playlists
          </span>
        )}
        <button
          onClick={onCreatePlaylist}
          aria-label="Create playlist"
          title="Create Playlist"
          className="pw-focus-ring p-1.5 rounded-xl hover:bg-black/5 cursor-pointer"
          style={{ color: 'var(--pw-text-secondary)' }}
        >
          <Plus className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto px-2 py-2 space-y-1">
        {playlists.map((pl) => {
          const isActive = active.kind === 'playlist' && active.id === pl.id;
          return (
            <button
              key={pl.id}
              onClick={() => onNavigate({ kind: 'playlist', id: pl.id, name: pl.name })}
              aria-current={isActive ? 'page' : undefined}
              className="pw-focus-ring w-full flex items-center gap-2.5 px-3 py-2 rounded-2xl text-xs transition-all cursor-pointer"
              style={{
                background: isActive ? 'var(--pw-nav-active)' : 'transparent',
                color: isActive ? 'var(--pw-text-primary)' : 'var(--pw-text-secondary)',
                fontWeight: isActive ? 600 : 500,
              }}
              title={pl.name}
            >
              <ListMusic
                className="w-4 h-4 shrink-0"
                style={{ color: isActive ? 'var(--pw-accent)' : 'var(--pw-text-muted)' }}
              />
              {!collapsed && (
                <>
                  <span className="truncate flex-1 text-left">{pl.name}</span>
                  <span className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                    {pl.trackCount}
                  </span>
                </>
              )}
            </button>
          );
        })}
      </div>

      <div className="p-2 border-t" style={{ borderColor: 'var(--pw-border-subtle)' }}>
        <button
          onClick={() => onNavigate({ kind: 'settings' })}
          aria-current={active.kind === 'settings' ? 'page' : undefined}
          className="pw-focus-ring w-full flex items-center gap-3 px-3 py-2 rounded-2xl text-[13px] font-medium transition-all cursor-pointer"
          style={{
            background: active.kind === 'settings' ? 'var(--pw-nav-active)' : 'transparent',
            color: active.kind === 'settings' ? 'var(--pw-text-primary)' : 'var(--pw-text-secondary)',
          }}
        >
          <Settings
            className="w-4 h-4 shrink-0"
            style={{ color: active.kind === 'settings' ? 'var(--pw-accent)' : 'var(--pw-text-secondary)' }}
          />
          {!collapsed && <span>Settings</span>}
        </button>
      </div>
    </aside>
  );
}
