import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import {
  CheckCircle2,
  Copy,
  Disc3,
  FolderPlus,
  Globe,
  HardDrive,
  Heart,
  Info,
  LayoutGrid,
  List,
  Play,
  Radio,
  RefreshCw,
  Search as SearchIcon,
  Shield,
  Sliders,
  Sparkles,
  Trash2,
  Zap,
} from 'lucide-react';
import { ArtworkImg } from './components/ArtworkImg';
import { EqPanel } from './components/EqPanel';
import { LyricsDrawer } from './components/LyricsDrawer';
import { MiniPlayer } from './components/MiniPlayer';
import { NowPlayingFull } from './components/NowPlayingFull';
import { PlayerBar } from './components/PlayerBar';
import { QueueDrawer } from './components/QueueDrawer';
import { type NavSection, Sidebar } from './components/Sidebar';
import { TitleBar } from './components/TitleBar';
import { TrackList } from './components/TrackList';
import { formatDuration, isTauriRuntime, musicApi, resolveArtworkSrc } from './services/api';
import { DynamicThemeEngine } from './services/dynamicThemeEngine';
import type {
  AlbumSummary,
  AppPreferences,
  ArtistSummary,
  AudioDeviceInfo,
  HybridMix,
  HybridRecommendationsResult,
  ListeningStats,
  LyricsResult,
  PlaybackStateSnapshot,
  Playlist,
  ProviderCapability,
  RemoteArtistResult,
  RemoteTrackResult,
  Track,
  UnifiedSearchResults,
} from './types/music';

const DEFAULT_PREFS: AppPreferences = {
  theme: 'soft-light-glass',
  closeToTray: true,
  destroyWebviewOnTray: false,
  autostartWindows: false,
  lyricOffsetMs: 0,
  glassIntensity: 0.75,
  glassProfile: 'balanced',
  dynamicColors: true,
  transparency: 0.82,
  animationIntensity: 'normal',
  batterySaver: false,
  lowPerformanceMode: false,
  listenbrainzEnabled: false,
  listenbrainzToken: null,
  listenbrainzUsername: null,
  jamendoClientId: null,
  soundcloudClientId: null,
  opensubsonicUrl: null,
  opensubsonicUser: null,
  opensubsonicToken: null,
  opensubsonicSalt: null,
  jellyfinUrl: null,
  jellyfinApiKey: null,
};

const INITIAL_PLAYBACK: PlaybackStateSnapshot = {
  status: 'stopped',
  currentTrack: null,
  positionMs: 0,
  durationMs: 0,
  volume: 0.85,
  muted: false,
  buffering: false,
  bufferedBytes: 0,
  shuffle: false,
  repeat: 'off',
  queue: [],
  queueIndex: null,
  activeDevice: null,
  lastError: null,
  spectrum: new Array(16).fill(0),
  dsp: {
    enabled: false,
    preset: 'Flat',
    preampDb: 0,
    bassBoostDb: 0,
    bandsDb: new Array(10).fill(0),
    normalizeVolume: true,
    playbackSpeed: 1.0,
    crossfadeMs: 0,
    balance: 0,
    mono: false,
  },
};

function getGreeting(): string {
  const hr = new Date().getHours();
  if (hr < 12) return 'Good morning';
  if (hr < 17) return 'Good afternoon';
  return 'Good evening';
}

function remoteToTrack(rt: RemoteTrackResult, idx: number): Track {
  return {
    id: -(idx + 1 + Math.floor(Math.random() * 100000)),
    sourceKind: rt.sourceKind,
    externalId: rt.externalId,
    filePath: rt.streamUrl,
    fileHash: null,
    title: rt.title,
    artist: rt.artist,
    album: rt.album ?? (rt.sourceKind === 'radio_browser' ? 'Live Radio' : rt.sourceKind),
    albumArtist: null,
    genre: rt.genre,
    year: null,
    trackNumber: null,
    discNumber: null,
    durationMs: rt.durationMs,
    sampleRate: null,
    bitrate: null,
    codec: rt.sourceKind === 'radio_browser' ? 'LIVE' : 'STREAM',
    artworkPath: rt.artworkUrl,
    liked: false,
    playCount: 0,
    addedAt: 0,
    modifiedAt: 0,
  };
}

export function App() {
  const [nav, setNav] = useState<NavSection>({ kind: 'home' });
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [playback, setPlayback] = useState<PlaybackStateSnapshot>(INITIAL_PLAYBACK);
  const [prefs, setPrefs] = useState<AppPreferences>(DEFAULT_PREFS);

  const [tracks, setTracks] = useState<Track[]>([]);
  const [albums, setAlbums] = useState<AlbumSummary[]>([]);
  const [artists, setArtists] = useState<ArtistSummary[]>([]);
  const [playlists, setPlaylists] = useState<Playlist[]>([]);
  const [recentTracks, setRecentTracks] = useState<Track[]>([]);
  const [recentlyAdded, setRecentlyAdded] = useState<Track[]>([]);
  const [likedTracks, setLikedTracks] = useState<Track[]>([]);
  const [playlistTracks, setPlaylistTracks] = useState<Track[]>([]);
  const [watchedFolders, setWatchedFolders] = useState<string[]>([]);
  const [devices, setDevices] = useState<AudioDeviceInfo[]>([]);
  const [hybridRecs, setHybridRecs] = useState<HybridRecommendationsResult | null>(null);
  const [capabilities, setCapabilities] = useState<ProviderCapability[]>([]);
  const [stats, setStats] = useState<ListeningStats | null>(null);

  const [searchQuery, setSearchQuery] = useState('');
  const [searchFilter, setSearchFilter] = useState<'all' | 'songs' | 'artists' | 'albums' | 'playlists'>('all');
  const [searchHistory, setSearchHistory] = useState<string[]>([]);
  const [unifiedSearch, setUnifiedSearch] = useState<UnifiedSearchResults | null>(null);
  const [searching, setSearching] = useState(false);

  const [audiusTrending, setAudiusTrending] = useState<RemoteTrackResult[]>([]);
  const [exploreGenre, setExploreGenre] = useState<string>('All');
  const [radioLang, setRadioLang] = useState<string>('kannada');
  const [radioStations, setRadioStations] = useState<RemoteTrackResult[]>([]);
  const [remoteArtist, setRemoteArtist] = useState<RemoteArtistResult | null>(null);
  const [remoteArtistTracks, setRemoteArtistTracks] = useState<RemoteTrackResult[]>([]);

  const [libraryView, setLibraryView] = useState<'list' | 'grid'>('list');
  const [librarySort, setLibrarySort] = useState<'title' | 'artist' | 'recent' | 'plays'>('title');
  const [settingsTab, setSettingsTab] = useState<
    'appearance' | 'audio' | 'services' | 'recommendations' | 'storage' | 'performance' | 'about'
  >('appearance');

  const [queueOpen, setQueueOpen] = useState(false);
  const [eqOpen, setEqOpen] = useState(false);
  const [lyricsOpen, setLyricsOpen] = useState(false);
  const [fullOpen, setFullOpen] = useState(false);
  const [miniMode, setMiniMode] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);

  const [lyrics, setLyrics] = useState<LyricsResult | null>(null);
  const [lyricsLoading, setLyricsLoading] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [loadingLibrary, setLoadingLibrary] = useState(false);
  const scrobbleRef = useRef<{ key: string; listenedMs: number; lastTickAt: number; submitted: boolean }>({
    key: '',
    listenedMs: 0,
    lastTickAt: 0,
    submitted: false,
  });

  const refreshLibrary = useCallback(async () => {
    if (!isTauriRuntime()) return;
    setLoadingLibrary(true);
    try {
      const [tr, al, ar, pl, rc, ra, lk, wf, dev, pr, hb, st, hist, caps] = await Promise.all([
        musicApi.listTracks(500, 0),
        musicApi.listAlbums(),
        musicApi.listArtists(),
        musicApi.listPlaylists(),
        musicApi.listRecentlyPlayed(30),
        musicApi.listRecentlyAdded(24),
        musicApi.listLikedTracks(),
        musicApi.listWatchedFolders(),
        musicApi.listAudioDevices(),
        musicApi.getPreferences(),
        musicApi.getHybridRecommendations().catch(() => null),
        musicApi.getListeningStats().catch(() => null),
        musicApi.listSearchHistory().catch(() => []),
        musicApi.getProviderCapabilities().catch(() => []),
      ]);
      setTracks(tr);
      setAlbums(al);
      setArtists(ar);
      setPlaylists(pl);
      setRecentTracks(rc);
      setRecentlyAdded(ra);
      setLikedTracks(lk);
      setWatchedFolders(wf);
      setDevices(dev);
      setPrefs({ ...DEFAULT_PREFS, ...pr });
      if (hb) setHybridRecs(hb);
      if (st) setStats(st);
      setSearchHistory(hist);
      setCapabilities(caps);
    } catch (err) {
      setStatusMessage(String(err));
    } finally {
      setLoadingLibrary(false);
    }
  }, []);

  useEffect(() => {
    void refreshLibrary();
    if (!isTauriRuntime()) {
      DynamicThemeEngine.applyAppearance(
        {
          primaryAccent: '#6B5CE7',
          secondaryAccent: '#4C8CE6',
          ambient1: '#DCD2F3',
          ambient2: '#DCEAF7',
          ambient3: '#F5D5CB',
          glassTint: 'rgba(255,255,255,0.74)',
          progressColor: '#6B5CE7',
          activeNav: 'rgba(220,210,243,0.58)',
          buttonHighlight: 'rgba(107,92,231,0.14)',
        },
        DEFAULT_PREFS,
      );
      return;
    }

    musicApi.getPlaybackState().then(setPlayback).catch(() => undefined);
    const unlistenPromise = listen<PlaybackStateSnapshot>('player://tick', (ev) => {
      setPlayback(ev.payload);
    });
    return () => {
      void unlistenPromise.then((u) => u());
    };
  }, [refreshLibrary]);

  // DynamicThemeEngine: extract & smoothly transition palette when track artwork or prefs change
  useEffect(() => {
    const src = resolveArtworkSrc(playback.currentTrack?.artworkPath ?? null);
    void DynamicThemeEngine.updateForTrack(src, prefs);
  }, [playback.currentTrack?.artworkPath, prefs]);

  // Fetch lyrics on track change (scrobbling happens only on qualified listening below)
  useEffect(() => {
    const t = playback.currentTrack;
    if (!t || !isTauriRuntime()) {
      setLyrics(null);
      return;
    }
    let active = true;
    setLyricsLoading(true);
    musicApi
      .getLyrics(t.title, t.artist, t.album, Math.round(t.durationMs / 1000))
      .then((res) => {
        if (active) setLyrics(res);
      })
      .catch(() => {
        if (active) setLyrics(null);
      })
      .finally(() => {
        if (active) setLyricsLoading(false);
      });

    return () => {
      active = false;
    };
  }, [playback.currentTrack?.id, playback.currentTrack?.title]);

  // Qualified ListenBrainz scrobbling: submit once after playing >= min(50% duration, 4 minutes),
  // requiring duration >= 30s and excluding live radio streams.
  useEffect(() => {
    const t = playback.currentTrack;
    if (!t || !isTauriRuntime() || !prefs.listenbrainzEnabled || !prefs.listenbrainzToken) return;
    if (t.sourceKind === 'radio_browser' || playback.durationMs < 30_000) return;

    const key = `${t.sourceKind}:${t.externalId ?? t.filePath}`;
    const now = Date.now();
    if (scrobbleRef.current.key !== key) {
      scrobbleRef.current = { key, listenedMs: 0, lastTickAt: now, submitted: false };
      return;
    }
    if (playback.status === 'playing') {
      const delta = Math.min(2000, Math.max(0, now - scrobbleRef.current.lastTickAt));
      scrobbleRef.current.listenedMs += delta;
    }
    scrobbleRef.current.lastTickAt = now;

    const thresholdMs = Math.min(Math.floor(playback.durationMs / 2), 240_000);
    if (!scrobbleRef.current.submitted && scrobbleRef.current.listenedMs >= thresholdMs) {
      scrobbleRef.current.submitted = true;
      void musicApi.submitListenBrainzScrobble(t.artist, t.title, t.album).catch(() => undefined);
    }
  }, [
    playback.currentTrack?.id,
    playback.status,
    playback.positionMs,
    playback.durationMs,
    prefs.listenbrainzEnabled,
    prefs.listenbrainzToken,
  ]);

  // Debounced unified search
  useEffect(() => {
    if (!isTauriRuntime()) return;
    const trimmed = searchQuery.trim();
    if (!trimmed) {
      setUnifiedSearch(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(async () => {
      setSearching(true);
      try {
        const res = await musicApi.searchUnified(trimmed, true, true);
        if (!cancelled) {
          setUnifiedSearch(res);
          const hist = await musicApi.listSearchHistory().catch(() => []);
          if (!cancelled) setSearchHistory(hist);
        }
      } catch (err) {
        if (!cancelled) setStatusMessage(String(err));
      } finally {
        if (!cancelled) setSearching(false);
      }
    }, 280);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [searchQuery]);

  // Explore & regional radio loaders
  useEffect(() => {
    if (!isTauriRuntime() || nav.kind !== 'explore') return;
    const g = exploreGenre === 'All' ? undefined : exploreGenre;
    musicApi.getAudiusTrending(g, 20, 0).then(setAudiusTrending).catch(() => undefined);
    musicApi.getRegionalRadio(radioLang).then(setRadioStations).catch(() => undefined);
  }, [nav.kind, exploreGenre, radioLang]);

  useEffect(() => {
    if (!isTauriRuntime() || nav.kind !== 'playlist') return;
    musicApi.listPlaylistTracks(nav.id).then(setPlaylistTracks).catch(() => undefined);
  }, [nav]);

  useEffect(() => {
    if (!isTauriRuntime() || nav.kind !== 'remote_artist') return;
    musicApi
      .getAudiusArtistTracks(nav.userId)
      .then(([artist, list]) => {
        setRemoteArtist(artist);
        setRemoteArtistTracks(list);
      })
      .catch(() => undefined);
  }, [nav]);

  const handleAddFolder = async () => {
    if (!isTauriRuntime()) return;
    const selected = await openDialog({ directory: true, multiple: false, title: 'Select Music Folder' });
    if (typeof selected === 'string') {
      setStatusMessage(`Scanning ${selected}...`);
      try {
        const sum = await musicApi.scanFolder(selected);
        setStatusMessage(`Indexed ${sum.added} new, ${sum.updated} updated (${sum.scannedFiles} files)`);
        await refreshLibrary();
      } catch (err) {
        setStatusMessage(String(err));
      }
    }
  };

  const handlePlayQueue = async (list: Track[], index: number) => {
    if (!isTauriRuntime()) return;
    await musicApi.playQueue(list, index);
    const snap = await musicApi.getPlaybackState();
    setPlayback(snap);
  };

  const handlePlayRemote = async (list: RemoteTrackResult[], index: number) => {
    if (!isTauriRuntime()) return;
    const mapped = await Promise.all(
      list.map(async (rt, i) => {
        try {
          return await musicApi.persistRemoteTrack(rt);
        } catch {
          return remoteToTrack(rt, i);
        }
      }),
    );
    await handlePlayQueue(mapped, index);
    await refreshLibrary();
  };

  const handlePlayHybridMix = async (mix: HybridMix) => {
    const playable: Track[] = [];
    for (let idx = 0; idx < mix.items.length; idx++) {
      const item = mix.items[idx];
      if (item.localTrack) playable.push(item.localTrack);
      else if (item.remoteTrack) {
        try {
          playable.push(await musicApi.persistRemoteTrack(item.remoteTrack));
        } catch {
          playable.push(remoteToTrack(item.remoteTrack, idx));
        }
      }
    }
    if (playable.length === 0) {
      setStatusMessage('This mix currently has metadata-only entries with no playable source connected.');
      return;
    }
    await handlePlayQueue(playable, 0);
    await refreshLibrary();
  };

  const handleToggleLike = async (trackId: number) => {
    if (!isTauriRuntime() || trackId < 0) return;
    await musicApi.toggleLikeTrack(trackId);
    await refreshLibrary();
  };

  const handleCreatePlaylist = async () => {
    if (!isTauriRuntime()) return;
    const name = window.prompt('New playlist name:');
    if (name && name.trim()) {
      await musicApi.createPlaylist(name.trim());
      await refreshLibrary();
    }
  };

  const savePrefs = async (next: AppPreferences) => {
    setPrefs(next);
    if (isTauriRuntime()) {
      await musicApi.setPreferences(next);
    }
  };

  const handleCycleTheme = () => {
    const order: AppPreferences['theme'][] = ['soft-light-glass', 'light', 'dark', 'amoled'];
    const idx = order.indexOf(prefs.theme);
    const nextTheme = order[(idx + 1) % order.length];
    void savePrefs({ ...prefs, theme: nextTheme });
  };

  const sortedLibraryTracks = useMemo(() => {
    const copy = [...tracks];
    if (librarySort === 'title') copy.sort((a, b) => a.title.localeCompare(b.title));
    else if (librarySort === 'artist') copy.sort((a, b) => a.artist.localeCompare(b.artist));
    else if (librarySort === 'recent') copy.sort((a, b) => b.addedAt - a.addedAt);
    else if (librarySort === 'plays') copy.sort((a, b) => b.playCount - a.playCount);
    return copy;
  }, [tracks, librarySort]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT')) {
        return;
      }
      if (e.code === 'Space') {
        e.preventDefault();
        if (playback.status === 'playing') void musicApi.pause();
        else void musicApi.resume();
      } else if (e.ctrlKey && e.code === 'ArrowRight') {
        void musicApi.next();
      } else if (e.ctrlKey && e.code === 'ArrowLeft') {
        void musicApi.previous();
      } else if (e.ctrlKey && e.key === '1') {
        setNav({ kind: 'home' });
      } else if (e.ctrlKey && e.key === '2') {
        setNav({ kind: 'explore' });
      } else if (e.ctrlKey && e.key === '3') {
        setNav({ kind: 'search' });
      } else if (e.ctrlKey && e.key === '4') {
        setNav({ kind: 'library' });
      } else if (e.ctrlKey && e.key === '5') {
        setNav({ kind: 'recent' });
      } else if (e.ctrlKey && e.key === '6') {
        setNav({ kind: 'liked' });
      } else if (e.ctrlKey && e.key === '7') {
        setNav({ kind: 'stats' });
      } else if (e.ctrlKey && e.key === ',') {
        setNav({ kind: 'settings' });
      } else if (e.ctrlKey && (e.key === 'e' || e.key === 'E')) {
        setEqOpen((v) => !v);
        setQueueOpen(false);
        setLyricsOpen(false);
      } else if (e.ctrlKey && (e.key === 'l' || e.key === 'L')) {
        setLyricsOpen((v) => !v);
        setQueueOpen(false);
        setEqOpen(false);
      } else if (e.ctrlKey && (e.key === 'q' || e.key === 'Q')) {
        setQueueOpen((v) => !v);
        setEqOpen(false);
        setLyricsOpen(false);
      } else if (e.ctrlKey && (e.key === 'f' || e.key === 'F')) {
        setFullOpen((v) => !v);
      } else if (e.ctrlKey && (e.key === 'm' || e.key === 'M')) {
        setMiniMode((v) => !v);
      } else if (e.ctrlKey && (e.key === 't' || e.key === 'T')) {
        handleCycleTheme();
      } else if (e.ctrlKey && (e.key === 'g' || e.key === 'G')) {
        const order: AppPreferences['glassProfile'][] = ['full', 'balanced', 'eco'];
        const next = order[(order.indexOf(prefs.glassProfile ?? 'balanced') + 1) % order.length];
        void savePrefs({ ...prefs, glassProfile: next });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [playback.status]);

  if (miniMode) {
    return (
      <MiniPlayer
        state={playback}
        alwaysOnTop={alwaysOnTop}
        onToggleAlwaysOnTop={() => {
          const next = !alwaysOnTop;
          setAlwaysOnTop(next);
          if (isTauriRuntime()) void musicApi.windowSetAlwaysOnTop(next);
        }}
        onTogglePlay={() => (playback.status === 'playing' ? void musicApi.pause() : void musicApi.resume())}
        onNext={() => void musicApi.next()}
        onPrevious={() => void musicApi.previous()}
        onExpand={() => setMiniMode(false)}
      />
    );
  }

  return (
    <div className="h-screen w-screen pw-ambient-canvas flex flex-col overflow-hidden select-none">
      <TitleBar
        searchQuery={searchQuery}
        onSearchChange={(q) => {
          setSearchQuery(q);
          if (q.trim() && nav.kind !== 'search') setNav({ kind: 'search' });
        }}
        onFocusSearch={() => setNav({ kind: 'search' })}
        prefs={prefs}
        onCycleTheme={handleCycleTheme}
        onOpenFolder={handleAddFolder}
      />

      <div className="flex-1 flex gap-3 px-3 pb-3 min-h-0 overflow-hidden">
        <Sidebar
          collapsed={sidebarCollapsed}
          onToggleCollapse={() => setSidebarCollapsed((v) => !v)}
          active={nav}
          onNavigate={setNav}
          playlists={playlists}
          onCreatePlaylist={handleCreatePlaylist}
        />

        <main
          aria-label="Main workspace"
          className="pw-glass-stage rounded-3xl flex-1 overflow-y-auto px-6 py-5 space-y-7 min-w-0"
        >
          {statusMessage && (
            <div className="pw-glass-card rounded-2xl px-4 py-2.5 text-xs flex items-center justify-between">
              <span>{statusMessage}</span>
              <button
                onClick={() => setStatusMessage(null)}
                className="font-semibold hover:underline cursor-pointer"
                style={{ color: 'var(--pw-accent)' }}
              >
                Dismiss
              </button>
            </div>
          )}

          {/* HOME */}
          {nav.kind === 'home' && (
            <div className="space-y-8">
              <section className="flex flex-wrap items-center justify-between gap-4">
                <div>
                  <h1 className="text-3xl font-bold tracking-tight">{getGreeting()}</h1>
                  <p className="text-sm mt-1" style={{ color: 'var(--pw-text-secondary)' }}>
                    {tracks.length} local tracks indexed · {hybridRecs?.cloudStatus ?? 'Ready'}
                  </p>
                </div>
                {recentTracks[0] && (
                  <button
                    onClick={() => void handlePlayQueue(recentTracks, 0)}
                    className="pw-glass-card pw-focus-ring rounded-2xl p-2.5 pr-4 flex items-center gap-3 cursor-pointer"
                  >
                    <div className="w-11 h-11 rounded-xl overflow-hidden shrink-0">
                      <ArtworkImg src={recentTracks[0].artworkPath} alt={recentTracks[0].album} className="w-full h-full" />
                    </div>
                    <div className="text-left min-w-0 max-w-[200px]">
                      <div className="text-[10px] font-semibold uppercase tracking-wider" style={{ color: 'var(--pw-accent)' }}>
                        Continue Listening
                      </div>
                      <div className="text-xs font-semibold truncate">{recentTracks[0].title}</div>
                      <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-muted)' }}>
                        {recentTracks[0].artist}
                      </div>
                    </div>
                    <Play className="w-4 h-4 fill-current shrink-0" style={{ color: 'var(--pw-accent)' }} />
                  </button>
                )}
              </section>

              {/* Hybrid Daily Flow & Personalized Mixes */}
              <section className="space-y-3">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2">
                    <Sparkles className="w-4 h-4" style={{ color: 'var(--pw-accent)' }} />
                    <h2 className="text-lg font-bold tracking-tight">Daily Flow &amp; Cloud Intelligence</h2>
                  </div>
                  <button
                    onClick={() => void refreshLibrary()}
                    className="pw-glass-pill px-3 py-1 rounded-full text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                  >
                    <RefreshCw className="w-3 h-3" />
                    <span>Refresh Mixes</span>
                  </button>
                </div>

                {hybridRecs && hybridRecs.mixes.length > 0 ? (
                  <div className="grid gap-4" style={{ gridTemplateColumns: 'repeat(auto-fill, minmax(240px, 1fr))' }}>
                    {hybridRecs.mixes.map((mix) => {
                      const playableCount = mix.items.filter((i) => i.availability !== 'unavailable').length;
                      return (
                        <div key={mix.id} className="pw-glass-card rounded-3xl p-4 flex flex-col justify-between gap-3">
                          <div className="space-y-1">
                            <div className="flex items-center justify-between gap-2">
                              <span className="pw-glass-pill text-[10px] font-semibold uppercase px-2 py-0.5 rounded-full" style={{ color: 'var(--pw-accent)' }}>
                                {mix.source === 'listenbrainz_hybrid' ? 'ListenBrainz CF' : 'Local Behavioral'}
                              </span>
                              <span className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                                {playableCount}/{mix.items.length} playable
                              </span>
                            </div>
                            <h3 className="text-base font-bold pt-1">{mix.title}</h3>
                            <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
                              {mix.subtitle}
                            </p>
                            <p className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                              {mix.reason}
                            </p>
                          </div>
                          <div className="flex items-center justify-between pt-2">
                            <div className="text-[11px] truncate max-w-[180px]" style={{ color: 'var(--pw-text-muted)' }}>
                              {mix.items[0] ? `${mix.items[0].title} · ${mix.items[0].artist}` : ''}
                            </div>
                            <button
                              onClick={() => void handlePlayHybridMix(mix)}
                              aria-label={`Play ${mix.title}`}
                              className="pw-btn-primary pw-focus-ring w-9 h-9 rounded-full flex items-center justify-center shrink-0 cursor-pointer"
                            >
                              <Play className="w-4 h-4 fill-current ml-0.5" />
                            </button>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                ) : (
                  <div className="pw-glass-card rounded-3xl p-6 text-sm" style={{ color: 'var(--pw-text-secondary)' }}>
                    Add a local music folder or explore Audius / Radio Browser to generate your personalized Daily Flow and Regional Mixes.
                  </div>
                )}
              </section>

              {/* Recommended Artists */}
              {hybridRecs && hybridRecs.recommendedArtists.length > 0 && (
                <section className="space-y-3">
                  <h2 className="text-lg font-bold tracking-tight">Recommended Artists</h2>
                  <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3.5">
                    {hybridRecs.recommendedArtists.map((ar) => (
                      <button
                        key={ar.name}
                        onClick={() => setNav({ kind: 'artist', artist: ar.name })}
                        className="pw-glass-card pw-focus-ring rounded-3xl p-3 text-center space-y-2 cursor-pointer"
                      >
                        <div className="w-20 h-20 mx-auto rounded-full overflow-hidden shadow-sm">
                          <ArtworkImg src={ar.artworkPath} alt={ar.name} className="w-full h-full" />
                        </div>
                        <div className="text-xs font-semibold truncate">{ar.name}</div>
                        <div className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                          {ar.localTrackCount} tracks
                        </div>
                      </button>
                    ))}
                  </div>
                </section>
              )}

              {/* Albums */}
              {albums.length > 0 && (
                <section className="space-y-3">
                  <h2 className="text-lg font-bold tracking-tight">Your Albums</h2>
                  <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                    {albums.slice(0, 10).map((al) => (
                      <button
                        key={`${al.album}-${al.artist}`}
                        onClick={() => setNav({ kind: 'album', album: al.album, artist: al.artist })}
                        className="pw-glass-card pw-focus-ring rounded-3xl p-3 text-left space-y-2 cursor-pointer"
                      >
                        <div className="aspect-square rounded-2xl overflow-hidden">
                          <ArtworkImg src={al.artworkPath} alt={al.album} className="w-full h-full" />
                        </div>
                        <div className="text-xs font-semibold truncate">{al.album}</div>
                        <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-muted)' }}>
                          {al.artist}
                        </div>
                      </button>
                    ))}
                  </div>
                </section>
              )}

              {/* Recently Played */}
              {recentTracks.length > 0 && (
                <section className="space-y-3">
                  <h2 className="text-lg font-bold tracking-tight">Recently Played</h2>
                  <TrackList
                    tracks={recentTracks.slice(0, 10)}
                    currentTrackId={playback.currentTrack?.id}
                    playlists={playlists}
                    onPlayTrack={handlePlayQueue}
                    onToggleLike={handleToggleLike}
                    onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
                    onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                    onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                  />
                </section>
              )}
            </div>
          )}

          {/* SEARCH */}
          {nav.kind === 'search' && (
            <div className="space-y-6">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">Unified Search</h1>
                  <p className="text-xs mt-0.5" style={{ color: 'var(--pw-text-secondary)' }}>
                    Queries Local FTS5, Audius, Internet Archive, Radio Browser, and configured Jamendo/SoundCloud in parallel
                  </p>
                </div>
                <div className="flex items-center gap-1.5">
                  {(['all', 'songs', 'artists', 'albums', 'playlists'] as const).map((f) => (
                    <button
                      key={f}
                      onClick={() => setSearchFilter(f)}
                      className="pw-focus-ring px-3 py-1.5 rounded-full text-xs font-semibold capitalize cursor-pointer"
                      style={{
                        background: searchFilter === f ? 'var(--pw-accent)' : 'var(--pw-surface-pill)',
                        color: searchFilter === f ? '#ffffff' : 'var(--pw-text-secondary)',
                      }}
                    >
                      {f}
                    </button>
                  ))}
                </div>
              </div>

              {!searchQuery.trim() && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4">
                  <div className="text-xs font-semibold uppercase tracking-wider" style={{ color: 'var(--pw-text-muted)' }}>
                    Quick Suggestions &amp; Recent Searches
                  </div>
                  <div className="flex flex-wrap gap-2">
                    {[...new Set([...searchHistory, 'synthwave', 'ambient', 'kannada', 'telugu', 'hindi lofi', 'tamil'])].map((q) => (
                      <button
                        key={q}
                        onClick={() => setSearchQuery(q)}
                        className="pw-glass-pill pw-focus-ring px-3.5 py-1.5 rounded-full text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                      >
                        <SearchIcon className="w-3 h-3" />
                        <span>{q}</span>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {searching && (
                <div className="space-y-2 animate-pulse">
                  <div className="h-10 rounded-2xl pw-glass-card" />
                  <div className="h-10 rounded-2xl pw-glass-card" />
                </div>
              )}

              {unifiedSearch && (
                <div className="space-y-6">
                  <div className="flex flex-wrap gap-2">
                    {unifiedSearch.providerStatuses.map((ps) => (
                      <span
                        key={ps.provider}
                        className="pw-glass-pill px-3 py-1 rounded-full text-[11px] font-medium"
                        style={{ color: ps.available ? 'var(--pw-accent)' : '#e11d48' }}
                      >
                        {ps.provider}: {ps.message}
                      </span>
                    ))}
                  </div>

                  {(searchFilter === 'all' || searchFilter === 'songs') && (
                    <>
                      {unifiedSearch.localTracks.length > 0 && (
                        <section className="space-y-2">
                          <h2 className="text-base font-bold">Local Library ({unifiedSearch.localTracks.length})</h2>
                          <TrackList
                            tracks={unifiedSearch.localTracks}
                            currentTrackId={playback.currentTrack?.id}
                            playlists={playlists}
                            onPlayTrack={handlePlayQueue}
                            onToggleLike={handleToggleLike}
                            onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
                          />
                        </section>
                      )}

                      <section className="space-y-2">
                        <h2 className="text-base font-bold">
                          Authorized Online &amp; Live Radio ({unifiedSearch.remoteTracks.length})
                        </h2>
                        {unifiedSearch.remoteTracks.length === 0 ? (
                          <div className="pw-glass-card rounded-2xl p-6 text-xs" style={{ color: 'var(--pw-text-muted)' }}>
                            No authorized remote tracks matched this query.
                          </div>
                        ) : (
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {unifiedSearch.remoteTracks.map((rt, idx) => (
                              <div
                                key={`${rt.sourceKind}-${rt.externalId}-${idx}`}
                                className="pw-glass-card rounded-2xl p-3 flex items-center justify-between gap-3"
                              >
                                <div className="flex items-center gap-3 min-w-0">
                                  <div className="w-11 h-11 rounded-xl overflow-hidden shrink-0">
                                    <ArtworkImg src={rt.artworkUrl} alt={rt.title} className="w-full h-full" />
                                  </div>
                                  <div className="min-w-0">
                                    <div className="text-xs font-semibold truncate">{rt.title}</div>
                                    <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-secondary)' }}>
                                      {rt.artist}
                                    </div>
                                    <div className="flex items-center gap-1.5 mt-1">
                                      <span className="pw-glass-pill px-2 py-0.5 rounded-full text-[10px] font-semibold uppercase">
                                        {rt.sourceKind}
                                      </span>
                                      <span className="pw-glass-pill px-2 py-0.5 rounded-full text-[10px]" style={{ color: 'var(--pw-accent)' }}>
                                        {rt.sourceKind === 'radio_browser'
                                          ? 'Live Radio'
                                          : rt.isExactRecording
                                            ? 'Exact Recording'
                                            : 'Indie / Remix'}
                                      </span>
                                    </div>
                                  </div>
                                </div>
                                <button
                                  onClick={() => void handlePlayRemote(unifiedSearch.remoteTracks, idx)}
                                  aria-label={`Play ${rt.title}`}
                                  className="pw-btn-primary pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center shrink-0 cursor-pointer"
                                >
                                  <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
                                </button>
                              </div>
                            ))}
                          </div>
                        )}
                      </section>
                    </>
                  )}

                  {(searchFilter === 'all' || searchFilter === 'artists') && unifiedSearch.remoteArtists.length > 0 && (
                    <section className="space-y-2">
                      <h2 className="text-base font-bold">Artists on Audius</h2>
                      <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
                        {unifiedSearch.remoteArtists.map((ra) => (
                          <button
                            key={ra.externalId}
                            onClick={() => setNav({ kind: 'remote_artist', userId: ra.externalId, name: ra.name })}
                            className="pw-glass-card pw-focus-ring rounded-2xl p-3 text-center space-y-2 cursor-pointer"
                          >
                            <div className="w-16 h-16 mx-auto rounded-full overflow-hidden">
                              <ArtworkImg src={ra.avatarUrl} alt={ra.name} className="w-full h-full" />
                            </div>
                            <div className="text-xs font-semibold truncate">{ra.name}</div>
                            <div className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                              {ra.trackCount} tracks
                            </div>
                          </button>
                        ))}
                      </div>
                    </section>
                  )}
                </div>
              )}
            </div>
          )}

          {/* EXPLORE */}
          {nav.kind === 'explore' && (
            <div className="space-y-7">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">Explore &amp; Regional Radio</h1>
                  <p className="text-xs mt-0.5" style={{ color: 'var(--pw-text-secondary)' }}>
                    Independent full-track discovery via Audius and live regional stations via Radio Browser
                  </p>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {['All', 'Electronic', 'Ambient', 'Lo-Fi', 'Classical', 'Hip-Hop/Rap'].map((g) => (
                    <button
                      key={g}
                      onClick={() => setExploreGenre(g)}
                      className="pw-focus-ring px-3 py-1.5 rounded-full text-xs font-semibold cursor-pointer"
                      style={{
                        background: exploreGenre === g ? 'var(--pw-accent)' : 'var(--pw-surface-pill)',
                        color: exploreGenre === g ? '#ffffff' : 'var(--pw-text-secondary)',
                      }}
                    >
                      {g}
                    </button>
                  ))}
                </div>
              </div>

              <section className="space-y-3">
                <h2 className="text-base font-bold">Trending Independent Tracks</h2>
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
                  {audiusTrending.map((rt, idx) => (
                    <div key={rt.externalId} className="pw-glass-card rounded-2xl p-3 flex items-center justify-between gap-3">
                      <div className="flex items-center gap-3 min-w-0">
                        <div className="w-11 h-11 rounded-xl overflow-hidden shrink-0">
                          <ArtworkImg src={rt.artworkUrl} alt={rt.title} className="w-full h-full" />
                        </div>
                        <div className="min-w-0">
                          <div className="text-xs font-semibold truncate">{rt.title}</div>
                          <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-secondary)' }}>
                            {rt.artist}
                          </div>
                        </div>
                      </div>
                      <button
                        onClick={() => void handlePlayRemote(audiusTrending, idx)}
                        aria-label={`Play ${rt.title}`}
                        className="pw-btn-primary pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center shrink-0 cursor-pointer"
                      >
                        <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
                      </button>
                    </div>
                  ))}
                </div>
              </section>

              <section className="space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <Radio className="w-4 h-4" style={{ color: 'var(--pw-accent)' }} />
                    <h2 className="text-base font-bold">Regional Live Radio</h2>
                  </div>
                  <div className="flex gap-1.5">
                    {['kannada', 'telugu', 'hindi', 'tamil', 'english'].map((lang) => (
                      <button
                        key={lang}
                        onClick={() => setRadioLang(lang)}
                        className="pw-focus-ring px-3 py-1 rounded-full text-xs font-semibold capitalize cursor-pointer"
                        style={{
                          background: radioLang === lang ? 'var(--pw-accent)' : 'var(--pw-surface-pill)',
                          color: radioLang === lang ? '#ffffff' : 'var(--pw-text-secondary)',
                        }}
                      >
                        {lang}
                      </button>
                    ))}
                  </div>
                </div>
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
                  {radioStations.map((st, idx) => (
                    <div key={`${st.externalId}-${idx}`} className="pw-glass-card rounded-2xl p-3 flex items-center justify-between gap-3">
                      <div className="min-w-0">
                        <div className="text-xs font-semibold truncate">{st.title}</div>
                        <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-muted)' }}>
                          {st.artist} · Live Broadcast
                        </div>
                      </div>
                      <button
                        onClick={() => void handlePlayRemote(radioStations, idx)}
                        aria-label={`Play station ${st.title}`}
                        className="pw-btn-primary pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center shrink-0 cursor-pointer"
                      >
                        <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
                      </button>
                    </div>
                  ))}
                </div>
              </section>
            </div>
          )}

          {/* LIBRARY */}
          {nav.kind === 'library' && (
            <div className="space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">Your Library ({tracks.length})</h1>
                  <p className="text-xs mt-0.5" style={{ color: 'var(--pw-text-secondary)' }}>
                    {albums.length} albums · {artists.length} artists
                  </p>
                </div>
                <div className="flex flex-wrap items-center gap-2">
                  <select
                    aria-label="Sort library"
                    value={librarySort}
                    onChange={(e) => setLibrarySort(e.target.value as typeof librarySort)}
                    className="pw-glass-pill rounded-full px-3 py-1.5 text-xs font-medium outline-none cursor-pointer"
                  >
                    <option value="title">Sort: Title</option>
                    <option value="artist">Sort: Artist</option>
                    <option value="recent">Sort: Recently Added</option>
                    <option value="plays">Sort: Most Played</option>
                  </select>
                  <button
                    onClick={() => setLibraryView((v) => (v === 'list' ? 'grid' : 'list'))}
                    aria-label="Toggle library view"
                    className="pw-glass-pill pw-focus-ring p-2 rounded-full cursor-pointer"
                  >
                    {libraryView === 'list' ? <LayoutGrid className="w-4 h-4" /> : <List className="w-4 h-4" />}
                  </button>
                  <button
                    onClick={() =>
                      void musicApi.pruneMissingFiles().then((n) => {
                        setStatusMessage(`Pruned ${n} missing local tracks`);
                        return refreshLibrary();
                      })
                    }
                    className="pw-glass-pill pw-focus-ring px-3 py-1.5 rounded-full text-xs font-medium cursor-pointer"
                  >
                    Prune Missing
                  </button>
                  <button onClick={handleAddFolder} className="pw-btn-primary pw-focus-ring px-3.5 py-1.5 rounded-full text-xs font-semibold cursor-pointer">
                    + Add Folder
                  </button>
                </div>
              </div>

              {libraryView === 'grid' ? (
                <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                  {albums.map((al) => (
                    <button
                      key={`${al.album}-${al.artist}`}
                      onClick={() => setNav({ kind: 'album', album: al.album, artist: al.artist })}
                      className="pw-glass-card pw-focus-ring rounded-3xl p-3 text-left space-y-2 cursor-pointer"
                    >
                      <div className="aspect-square rounded-2xl overflow-hidden">
                        <ArtworkImg src={al.artworkPath} alt={al.album} className="w-full h-full" />
                      </div>
                      <div className="text-xs font-semibold truncate">{al.album}</div>
                      <div className="text-[11px] truncate" style={{ color: 'var(--pw-text-muted)' }}>
                        {al.artist} · {al.trackCount} tracks
                      </div>
                    </button>
                  ))}
                </div>
              ) : (
                <TrackList
                  tracks={sortedLibraryTracks}
                  currentTrackId={playback.currentTrack?.id}
                  loading={loadingLibrary}
                  playlists={playlists}
                  onPlayTrack={handlePlayQueue}
                  onToggleLike={handleToggleLike}
                  onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
                  onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                  onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                />
              )}
            </div>
          )}

          {/* RECENT & LIKED */}
          {nav.kind === 'recent' && (
            <div className="space-y-5">
              <h1 className="text-2xl font-bold tracking-tight">Recently Played &amp; Added</h1>
              <TrackList
                tracks={recentTracks.length ? recentTracks : recentlyAdded}
                currentTrackId={playback.currentTrack?.id}
                playlists={playlists}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
              />
            </div>
          )}

          {nav.kind === 'liked' && (
            <div className="space-y-5">
              <div className="flex items-center gap-3">
                <div className="w-12 h-12 rounded-2xl flex items-center justify-center bg-rose-500/15 text-rose-500">
                  <Heart className="w-6 h-6 fill-current" />
                </div>
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">Liked Songs</h1>
                  <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
                    {likedTracks.length} favourites
                  </p>
                </div>
              </div>
              <TrackList
                tracks={likedTracks}
                currentTrackId={playback.currentTrack?.id}
                playlists={playlists}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
              />
            </div>
          )}

          {/* STATS */}
          {nav.kind === 'stats' && (
            <div className="space-y-6">
              <h1 className="text-2xl font-bold tracking-tight">Listening Statistics</h1>
              {stats ? (
                <>
                  <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
                    {[
                      ['Total Plays', String(stats.totalPlays)],
                      ['Listening Time', `${Math.round(stats.totalListeningMs / 60000)} min`],
                      ['Liked Tracks', String(stats.likedCount)],
                      ['Library Size', String(stats.libraryTracks)],
                    ].map(([label, val]) => (
                      <div key={label} className="pw-glass-card rounded-3xl p-4">
                        <div className="text-xs" style={{ color: 'var(--pw-text-muted)' }}>{label}</div>
                        <div className="text-2xl font-bold mt-1">{val}</div>
                      </div>
                    ))}
                  </div>
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div className="pw-glass-card rounded-3xl p-4 space-y-2">
                      <h2 className="text-sm font-bold">Top Artists</h2>
                      {stats.topArtists.map(([name, cnt]) => (
                        <div key={name} className="flex justify-between text-xs py-1">
                          <span>{name}</span>
                          <span style={{ color: 'var(--pw-text-muted)' }}>{cnt} plays</span>
                        </div>
                      ))}
                    </div>
                    <div className="pw-glass-card rounded-3xl p-4 space-y-2">
                      <h2 className="text-sm font-bold">Top Genres</h2>
                      {stats.topGenres.map(([name, cnt]) => (
                        <div key={name} className="flex justify-between text-xs py-1">
                          <span>{name}</span>
                          <span style={{ color: 'var(--pw-text-muted)' }}>{cnt} plays</span>
                        </div>
                      ))}
                    </div>
                  </div>
                </>
              ) : (
                <p className="text-sm" style={{ color: 'var(--pw-text-muted)' }}>No listening statistics yet.</p>
              )}
            </div>
          )}

          {/* PLAYLIST */}
          {nav.kind === 'playlist' && (
            <div className="space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">{nav.name}</h1>
                  <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
                    {playlistTracks.length} tracks
                  </p>
                </div>
                <div className="flex items-center gap-2">
                  <button
                    onClick={() =>
                      void musicApi.exportPlaylistM3u8(nav.id).then((m3u) => {
                        void navigator.clipboard?.writeText(m3u);
                        setStatusMessage('Copied M3U8 playlist to clipboard');
                      })
                    }
                    className="pw-glass-pill pw-focus-ring px-3 py-1.5 rounded-full text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                  >
                    <Copy className="w-3.5 h-3.5" />
                    <span>Copy M3U8</span>
                  </button>
                  <button
                    onClick={() =>
                      void musicApi.deletePlaylist(nav.id).then(() => {
                        setNav({ kind: 'library' });
                        return refreshLibrary();
                      })
                    }
                    className="pw-glass-pill pw-focus-ring px-3 py-1.5 rounded-full text-xs font-medium text-rose-600 flex items-center gap-1.5 cursor-pointer"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                    <span>Delete Playlist</span>
                  </button>
                </div>
              </div>
              <TrackList
                tracks={playlistTracks}
                currentTrackId={playback.currentTrack?.id}
                playlists={playlists}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onRemoveFromPlaylist={(tid) =>
                  void musicApi.removeTrackFromPlaylist(nav.id, tid).then(async () => {
                    const updated = await musicApi.listPlaylistTracks(nav.id);
                    setPlaylistTracks(updated);
                    await refreshLibrary();
                  })
                }
              />
            </div>
          )}

          {/* ALBUM / ARTIST / REMOTE ARTIST */}
          {nav.kind === 'album' && (
            <div className="space-y-5">
              <div className="pw-glass-card rounded-3xl p-5 flex items-center gap-5">
                <div className="w-28 h-28 rounded-2xl overflow-hidden shrink-0">
                  <ArtworkImg
                    src={tracks.find((t) => t.album === nav.album)?.artworkPath ?? null}
                    alt={nav.album}
                    className="w-full h-full"
                  />
                </div>
                <div>
                  <span className="pw-glass-pill px-2.5 py-0.5 rounded-full text-[10px] font-semibold uppercase">Album</span>
                  <h1 className="text-2xl font-bold mt-1">{nav.album}</h1>
                  <button
                    onClick={() => setNav({ kind: 'artist', artist: nav.artist })}
                    className="text-sm hover:underline cursor-pointer"
                    style={{ color: 'var(--pw-text-secondary)' }}
                  >
                    {nav.artist}
                  </button>
                </div>
              </div>
              <TrackList
                tracks={tracks.filter((t) => t.album === nav.album && t.artist === nav.artist)}
                currentTrackId={playback.currentTrack?.id}
                playlists={playlists}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
              />
            </div>
          )}

          {nav.kind === 'artist' && (
            <div className="space-y-5">
              <div className="pw-glass-card rounded-3xl p-5 flex items-center gap-5">
                <div className="w-24 h-24 rounded-full overflow-hidden shrink-0">
                  <ArtworkImg
                    src={tracks.find((t) => t.artist === nav.artist)?.artworkPath ?? null}
                    alt={nav.artist}
                    className="w-full h-full"
                  />
                </div>
                <div>
                  <span className="pw-glass-pill px-2.5 py-0.5 rounded-full text-[10px] font-semibold uppercase">Artist</span>
                  <h1 className="text-2xl font-bold mt-1">{nav.artist}</h1>
                  <p className="text-xs mt-1" style={{ color: 'var(--pw-text-secondary)' }}>
                    {tracks.filter((t) => t.artist === nav.artist).length} tracks in library
                  </p>
                </div>
              </div>
              <TrackList
                tracks={tracks.filter((t) => t.artist === nav.artist)}
                currentTrackId={playback.currentTrack?.id}
                playlists={playlists}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onAddToPlaylist={(pid, tid) => void musicApi.addTrackToPlaylist(pid, tid).then(refreshLibrary)}
              />
            </div>
          )}

          {nav.kind === 'remote_artist' && (
            <div className="space-y-5">
              <div className="pw-glass-card rounded-3xl p-5 flex items-center gap-5">
                <div className="w-24 h-24 rounded-full overflow-hidden shrink-0">
                  <ArtworkImg src={remoteArtist?.avatarUrl ?? null} alt={nav.name} className="w-full h-full" />
                </div>
                <div className="min-w-0">
                  <span className="pw-glass-pill px-2.5 py-0.5 rounded-full text-[10px] font-semibold uppercase">Audius Artist</span>
                  <h1 className="text-2xl font-bold mt-1">{remoteArtist?.name ?? nav.name}</h1>
                  {remoteArtist?.bio && (
                    <p className="text-xs mt-1 line-clamp-2" style={{ color: 'var(--pw-text-secondary)' }}>
                      {remoteArtist.bio}
                    </p>
                  )}
                </div>
              </div>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                {remoteArtistTracks.map((rt, idx) => (
                  <div key={rt.externalId} className="pw-glass-card rounded-2xl p-3 flex items-center justify-between gap-3">
                    <div className="min-w-0">
                      <div className="text-xs font-semibold truncate">{rt.title}</div>
                      <div className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                        {formatDuration(rt.durationMs)}
                      </div>
                    </div>
                    <button
                      onClick={() => void handlePlayRemote(remoteArtistTracks, idx)}
                      aria-label={`Play ${rt.title}`}
                      className="pw-btn-primary pw-focus-ring w-8 h-8 rounded-full flex items-center justify-center cursor-pointer"
                    >
                      <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* SETTINGS */}
          {nav.kind === 'settings' && (
            <div className="space-y-6">
              <div>
                <h1 className="text-2xl font-bold tracking-tight">Settings</h1>
                <p className="text-xs mt-0.5" style={{ color: 'var(--pw-text-secondary)' }}>
                  Appearance, Dynamic Glass, Audio DSP, Authorized Services, Cloud Recommendations &amp; Privacy
                </p>
              </div>

              <div className="flex flex-wrap gap-1.5">
                {(
                  [
                    ['appearance', 'Appearance & Glass', Sparkles],
                    ['audio', 'Audio & DSP', Sliders],
                    ['services', 'Connected Services', Globe],
                    ['recommendations', 'Cloud Recs & Privacy', Shield],
                    ['storage', 'Storage', HardDrive],
                    ['performance', 'Performance & Tray', Zap],
                    ['about', 'About', Info],
                  ] as const
                ).map(([id, label, Icon]) => (
                  <button
                    key={id}
                    onClick={() => setSettingsTab(id)}
                    className="pw-focus-ring px-3.5 py-2 rounded-full text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
                    style={{
                      background: settingsTab === id ? 'var(--pw-accent)' : 'var(--pw-surface-pill)',
                      color: settingsTab === id ? '#ffffff' : 'var(--pw-text-secondary)',
                    }}
                  >
                    <Icon className="w-3.5 h-3.5" />
                    <span>{label}</span>
                  </button>
                ))}
              </div>

              {settingsTab === 'appearance' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4 max-w-2xl text-sm">
                  <div className="flex items-center justify-between">
                    <span className="font-semibold">Theme</span>
                    <select
                      aria-label="Theme selector"
                      value={prefs.theme}
                      onChange={(e) => void savePrefs({ ...prefs, theme: e.target.value as AppPreferences['theme'] })}
                      className="pw-glass-pill rounded-xl px-3 py-1.5 text-xs outline-none"
                    >
                      <option value="soft-light-glass">Soft Light Dynamic Glass (Default)</option>
                      <option value="light">Clean Light</option>
                      <option value="dark">Dark Glass</option>
                      <option value="amoled">AMOLED Glass</option>
                    </select>
                  </div>
                  <div className="flex items-center justify-between">
                    <span>Glass Rendering Profile</span>
                    <select
                      aria-label="Glass rendering profile"
                      value={prefs.glassProfile ?? 'balanced'}
                      onChange={(e) =>
                        void savePrefs({
                          ...prefs,
                          glassProfile: e.target.value as AppPreferences['glassProfile'],
                        })
                      }
                      className="pw-glass-pill rounded-xl px-3 py-1.5 text-xs outline-none"
                    >
                      <option value="full">Full Glass (Maximum Blur &amp; Depth)</option>
                      <option value="balanced">Balanced Glass (Dock Blur Only)</option>
                      <option value="eco">Eco Glass (Minimal GPU Compositing)</option>
                    </select>
                  </div>
                  <label className="flex items-center justify-between">
                    <span>Dynamic Album-Art Accent Colors</span>
                    <input
                      type="checkbox"
                      checked={prefs.dynamicColors}
                      onChange={(e) => void savePrefs({ ...prefs, dynamicColors: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Glass Blur Intensity ({Math.round(prefs.glassIntensity * 100)}%)</span>
                    <input
                      type="range"
                      min={0}
                      max={1}
                      step={0.05}
                      value={prefs.glassIntensity}
                      onChange={(e) => void savePrefs({ ...prefs, glassIntensity: Number(e.target.value) })}
                      className="pw-slider w-40"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Surface Transparency ({Math.round(prefs.transparency * 100)}%)</span>
                    <input
                      type="range"
                      min={0.5}
                      max={0.96}
                      step={0.02}
                      value={prefs.transparency}
                      onChange={(e) => void savePrefs({ ...prefs, transparency: Number(e.target.value) })}
                      className="pw-slider w-40"
                    />
                  </label>
                  <div className="flex items-center justify-between">
                    <span>Animation Intensity</span>
                    <select
                      value={prefs.animationIntensity}
                      onChange={(e) =>
                        void savePrefs({
                          ...prefs,
                          animationIntensity: e.target.value as AppPreferences['animationIntensity'],
                        })
                      }
                      className="pw-glass-pill rounded-xl px-3 py-1.5 text-xs outline-none"
                    >
                      <option value="full">Full</option>
                      <option value="normal">Normal</option>
                      <option value="reduced">Reduced</option>
                      <option value="off">Off</option>
                    </select>
                  </div>
                </div>
              )}

              {settingsTab === 'audio' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4 max-w-2xl text-sm">
                  <div className="flex items-center justify-between">
                    <span className="font-semibold">Audio Output Device</span>
                    <select
                      aria-label="Audio output device"
                      value={playback.activeDevice ?? ''}
                      onChange={(e) => void musicApi.setAudioDevice(e.target.value || null)}
                      className="pw-glass-pill rounded-xl px-3 py-1.5 text-xs outline-none max-w-xs"
                    >
                      <option value="">System Default (WASAPI)</option>
                      {devices.map((d) => (
                        <option key={d.name} value={d.name}>
                          {d.name} {d.isDefault ? '(Default)' : ''}
                        </option>
                      ))}
                    </select>
                  </div>
                  <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
                    Native Rust DSP Engine (Symphonia + CPAL + Rubato + 10-band EQ + ReplayGain) is active for Local, Audius, Jamendo, Internet Archive, Radio Browser, Navidrome, and Jellyfin sources.
                  </p>
                </div>
              )}

              {settingsTab === 'services' && (
                <div className="space-y-4 max-w-4xl">
                  <div className="pw-glass-card rounded-3xl p-5 space-y-3 text-xs">
                    <h2 className="text-sm font-bold">Optional Authorized API Keys (Stored Locally)</h2>
                    <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                      <label className="space-y-1">
                        <span className="font-medium">Jamendo Client ID (Non-Commercial CC API)</span>
                        <input
                          type="text"
                          value={prefs.jamendoClientId ?? ''}
                          placeholder="Optional Jamendo client_id"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, jamendoClientId: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">SoundCloud Artist Pro Client ID</span>
                        <input
                          type="text"
                          value={prefs.soundcloudClientId ?? ''}
                          placeholder="Optional authorized SoundCloud client_id"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, soundcloudClientId: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">Navidrome / OpenSubsonic URL</span>
                        <input
                          type="text"
                          value={prefs.opensubsonicUrl ?? ''}
                          placeholder="https://music.example.com"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, opensubsonicUrl: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">OpenSubsonic Username</span>
                        <input
                          type="text"
                          value={prefs.opensubsonicUser ?? ''}
                          placeholder="Username"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, opensubsonicUser: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">OpenSubsonic Token (MD5 auth)</span>
                        <input
                          type="password"
                          value={prefs.opensubsonicToken ?? ''}
                          placeholder="md5(password + salt)"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, opensubsonicToken: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">OpenSubsonic Salt</span>
                        <input
                          type="text"
                          value={prefs.opensubsonicSalt ?? ''}
                          placeholder="Auth salt"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, opensubsonicSalt: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">Jellyfin Server URL</span>
                        <input
                          type="text"
                          value={prefs.jellyfinUrl ?? ''}
                          placeholder="https://jellyfin.example.com"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, jellyfinUrl: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                      <label className="space-y-1">
                        <span className="font-medium">Jellyfin API Key</span>
                        <input
                          type="password"
                          value={prefs.jellyfinApiKey ?? ''}
                          placeholder="Stored locally in SQLite only"
                          onChange={(e) =>
                            void savePrefs({ ...prefs, jellyfinApiKey: e.target.value || null })
                          }
                          className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                        />
                      </label>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    {capabilities.map((cap) => (
                      <div key={cap.provider} className="pw-glass-card rounded-2xl p-4 space-y-1.5 text-xs">
                        <div className="flex items-center justify-between">
                          <span className="font-bold text-sm">{cap.displayName}</span>
                          <span
                            className="pw-glass-pill px-2 py-0.5 rounded-full text-[10px] font-semibold flex items-center gap-1"
                            style={{ color: cap.enabled ? '#059669' : 'var(--pw-text-muted)' }}
                          >
                            <CheckCircle2 className="w-3 h-3" />
                            {cap.enabled ? 'Enabled' : 'Config Required'}
                          </span>
                        </div>
                        <div style={{ color: 'var(--pw-text-secondary)' }}>{cap.audioQuality}</div>
                        <div className="text-[11px]" style={{ color: 'var(--pw-text-muted)' }}>
                          {cap.restrictions}
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {settingsTab === 'recommendations' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4 max-w-2xl text-sm">
                  <label className="flex items-center justify-between">
                    <div>
                      <div className="font-semibold">Enable ListenBrainz + MusicBrainz Cloud Discovery</div>
                      <div className="text-xs" style={{ color: 'var(--pw-text-muted)' }}>
                        Opt-in consent: queries MusicBrainz MBIDs and ListenBrainz CF radio.
                      </div>
                    </div>
                    <input
                      type="checkbox"
                      checked={prefs.listenbrainzEnabled}
                      onChange={(e) => void savePrefs({ ...prefs, listenbrainzEnabled: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="block space-y-1 text-xs">
                    <span className="font-medium">ListenBrainz Username (Optional)</span>
                    <input
                      type="text"
                      value={prefs.listenbrainzUsername ?? ''}
                      placeholder="Your ListenBrainz handle"
                      onChange={(e) =>
                        void savePrefs({ ...prefs, listenbrainzUsername: e.target.value || null })
                      }
                      className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                    />
                  </label>
                  <label className="block space-y-1 text-xs">
                    <span className="font-medium">ListenBrainz User Token (Optional, for opt-in scrobbling)</span>
                    <input
                      type="password"
                      value={prefs.listenbrainzToken ?? ''}
                      placeholder="Stored locally in SQLite only"
                      onChange={(e) =>
                        void savePrefs({ ...prefs, listenbrainzToken: e.target.value || null })
                      }
                      className="pw-glass-pill w-full px-3 py-2 rounded-xl outline-none"
                    />
                  </label>
                </div>
              )}

              {settingsTab === 'storage' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4 max-w-2xl text-sm">
                  <div className="flex items-center justify-between">
                    <span className="font-semibold">Watched Local Folders ({watchedFolders.length})</span>
                    <button onClick={handleAddFolder} className="pw-btn-primary px-3 py-1.5 rounded-full text-xs font-semibold flex items-center gap-1.5 cursor-pointer">
                      <FolderPlus className="w-3.5 h-3.5" />
                      <span>Add Folder</span>
                    </button>
                  </div>
                  <div className="space-y-1.5 text-xs">
                    {watchedFolders.map((f) => (
                      <div key={f} className="pw-glass-pill px-3 py-2 rounded-xl truncate">
                        {f}
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {settingsTab === 'performance' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-4 max-w-2xl text-sm">
                  <label className="flex items-center justify-between">
                    <div>
                      <div className="font-semibold">Low-Performance Mode (Disable Backdrop Blur)</div>
                      <div className="text-xs" style={{ color: 'var(--pw-text-muted)' }}>
                        Keeps Soft Light pastel aesthetic without compositor blur overhead.
                      </div>
                    </div>
                    <input
                      type="checkbox"
                      checked={prefs.lowPerformanceMode}
                      onChange={(e) => void savePrefs({ ...prefs, lowPerformanceMode: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Battery Saver (Reduced Motion + Blur Off)</span>
                    <input
                      type="checkbox"
                      checked={prefs.batterySaver}
                      onChange={(e) => void savePrefs({ ...prefs, batterySaver: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Close to System Tray</span>
                    <input
                      type="checkbox"
                      checked={prefs.closeToTray}
                      onChange={(e) => void savePrefs({ ...prefs, closeToTray: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Destroy WebView on Tray Minimize (Low Background RAM)</span>
                    <input
                      type="checkbox"
                      checked={prefs.destroyWebviewOnTray}
                      onChange={(e) => void savePrefs({ ...prefs, destroyWebviewOnTray: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                  <label className="flex items-center justify-between">
                    <span>Launch at Windows Startup</span>
                    <input
                      type="checkbox"
                      checked={prefs.autostartWindows}
                      onChange={(e) => void savePrefs({ ...prefs, autostartWindows: e.target.checked })}
                      className="pw-slider w-4 h-4"
                    />
                  </label>
                </div>
              )}

              {settingsTab === 'about' && (
                <div className="pw-glass-card rounded-3xl p-5 space-y-2 max-w-2xl text-sm">
                  <div className="flex items-center gap-2 font-bold text-base">
                    <Disc3 className="w-5 h-5" style={{ color: 'var(--pw-accent)' }} />
                    <span>PulseWave 2.0.0-alpha.1 · Soft Light Dynamic Glass</span>
                  </div>
                  <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
                    Independent ad-free desktop music player powered by Rust, Tauri v2, Symphonia, CPAL/WASAPI, Rubato, SQLite FTS5, ListenBrainz, and MusicBrainz.
                  </p>
                </div>
              )}
            </div>
          )}
        </main>

        <QueueDrawer
          open={queueOpen}
          queue={playback.queue}
          currentIndex={playback.queueIndex}
          onClose={() => setQueueOpen(false)}
          onSelectIndex={(idx) => void handlePlayQueue(playback.queue, idx)}
        />

        <EqPanel
          open={eqOpen}
          config={playback.dsp}
          spectrum={playback.spectrum}
          onClose={() => setEqOpen(false)}
          onChange={(next) => {
            setPlayback((p) => ({ ...p, dsp: next }));
            if (isTauriRuntime()) void musicApi.setDspConfig(next);
          }}
          onSelectPreset={async (preset) => {
            if (!isTauriRuntime()) return;
            const bands = await musicApi.getEqPresetBands(preset);
            const next = { ...playback.dsp, enabled: true, preset, bandsDb: bands };
            setPlayback((p) => ({ ...p, dsp: next }));
            await musicApi.setDspConfig(next);
          }}
        />

        <LyricsDrawer
          open={lyricsOpen}
          loading={lyricsLoading}
          lyrics={lyrics}
          positionMs={playback.positionMs}
          offsetMs={prefs.lyricOffsetMs}
          onChangeOffset={(delta) => void savePrefs({ ...prefs, lyricOffsetMs: prefs.lyricOffsetMs + delta })}
          onClose={() => setLyricsOpen(false)}
        />
      </div>

      <div className="px-3 pb-3">
        <PlayerBar
          state={playback}
          queueOpen={queueOpen}
          eqOpen={eqOpen}
          lyricsOpen={lyricsOpen}
          onTogglePlay={() => (playback.status === 'playing' ? void musicApi.pause() : void musicApi.resume())}
          onNext={() => void musicApi.next()}
          onPrevious={() => void musicApi.previous()}
          onSeek={(ms) => void musicApi.seek(ms)}
          onVolumeChange={(v) => void musicApi.setVolume(v)}
          onToggleMute={() => void musicApi.setMuted(!playback.muted)}
          onToggleShuffle={() => void musicApi.toggleShuffle()}
          onCycleRepeat={() => void musicApi.cycleRepeat()}
          onToggleQueue={() => {
            setQueueOpen((v) => !v);
            setEqOpen(false);
            setLyricsOpen(false);
          }}
          onToggleEq={() => {
            setEqOpen((v) => !v);
            setQueueOpen(false);
            setLyricsOpen(false);
          }}
          onToggleLyrics={() => {
            setLyricsOpen((v) => !v);
            setQueueOpen(false);
            setEqOpen(false);
          }}
          onOpenFull={() => setFullOpen(true)}
          onToggleMini={() => setMiniMode(true)}
        />
      </div>

      <NowPlayingFull
        open={fullOpen}
        state={playback}
        lyrics={lyrics}
        onClose={() => setFullOpen(false)}
        onTogglePlay={() => (playback.status === 'playing' ? void musicApi.pause() : void musicApi.resume())}
        onNext={() => void musicApi.next()}
        onPrevious={() => void musicApi.previous()}
        onSeek={(ms) => void musicApi.seek(ms)}
        onOpenQueue={() => setQueueOpen(true)}
        onOpenLyrics={() => setLyricsOpen(true)}
      />
    </div>
  );
}

export default App;
