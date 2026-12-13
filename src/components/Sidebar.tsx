import {
  BarChart3,
  Clock,
  Compass,
  Flame,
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
    { kind: 'explore', label: 'Explore', icon: Flame },
    { kind: 'search', label: 'Search', icon: Search },
    { kind: 'library', label: 'Your Library', icon: Library },
    { kind: 'recent', label: 'Recently Played', icon: Clock },
    { kind: 'liked', label: 'Liked Songs', icon: Heart },
    { kind: 'stats', label: 'Listening Stats', icon: BarChart3 },
  ];

  return (
    <aside
      className={`flex flex-col bg-zinc-950 border-r border-zinc-800/80 transition-all duration-200 ${
        collapsed ? 'w-16' : 'w-64'
      } shrink-0`}
    >
      <div className="flex items-center justify-between px-4 h-14 border-b border-zinc-800/60">
        {!collapsed && (
          <div className="flex items-center gap-2.5">
            <div className="w-7 h-7 rounded-lg bg-emerald-500 flex items-center justify-center shadow-sm">
              <Compass className="w-4 h-4 text-zinc-950" />
            </div>
            <span className="font-semibold tracking-tight text-zinc-100">PulseWave</span>
          </div>
        )}
        <button
          onClick={onToggleCollapse}
          aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          className="p-1.5 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/70 transition-colors"
        >
          {collapsed ? <PanelLeftOpen className="w-4 h-4" /> : <PanelLeftClose className="w-4 h-4" />}
        </button>
      </div>

      <nav className="p-2 space-y-1">
        {navItems.map((item) => {
          const Icon = item.icon;
          const isActive = active.kind === item.kind;
          return (
            <button
              key={item.kind}
              onClick={() => onNavigate({ kind: item.kind } as NavSection)}
              className={`w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors ${
                isActive
                  ? 'bg-zinc-800/90 text-emerald-400'
                  : 'text-zinc-400 hover:text-zinc-100 hover:bg-zinc-900'
              }`}
              title={collapsed ? item.label : undefined}
            >
              <Icon className="w-4 h-4 shrink-0" />
              {!collapsed && <span className="truncate">{item.label}</span>}
            </button>
          );
        })}
      </nav>

      <div className="mt-2 px-3 flex items-center justify-between">
        {!collapsed && (
          <span className="text-xs font-semibold uppercase tracking-wider text-zinc-500">
            Playlists
          </span>
        )}
        <button
          onClick={onCreatePlaylist}
          aria-label="Create playlist"
          title="Create playlist"
          className="p-1 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/70 transition-colors"
        >
          <Plus className="w-4 h-4" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto px-2 py-2 space-y-0.5">
        {playlists.map((pl) => {
          const isActive = active.kind === 'playlist' && active.id === pl.id;
          return (
            <button
              key={pl.id}
              onClick={() => onNavigate({ kind: 'playlist', id: pl.id, name: pl.name })}
              className={`w-full flex items-center gap-2.5 px-3 py-1.5 rounded-md text-sm transition-colors ${
                isActive
                  ? 'bg-zinc-800 text-zinc-100'
                  : 'text-zinc-400 hover:text-zinc-100 hover:bg-zinc-900/70'
              }`}
              title={pl.name}
            >
              <ListMusic className="w-4 h-4 shrink-0 text-zinc-500" />
              {!collapsed && <span className="truncate flex-1 text-left">{pl.name}</span>}
            </button>
          );
        })}
      </div>

      <div className="p-2 border-t border-zinc-800/60">
        <button
          onClick={() => onNavigate({ kind: 'settings' })}
          className={`w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors ${
            active.kind === 'settings'
              ? 'bg-zinc-800/90 text-emerald-400'
              : 'text-zinc-400 hover:text-zinc-100 hover:bg-zinc-900'
          }`}
        >
          <Settings className="w-4 h-4 shrink-0" />
          {!collapsed && <span>Settings</span>}
        </button>
      </div>
    </aside>
  );
}
