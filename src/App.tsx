import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';
import {
  BarChart3,
  Flame,
  FolderPlus,
  Globe,
  Maximize2,
  Moon,
  Music2,
  Pause,
  Play,
  Radio,
  Search as SearchIcon,
  Sparkles,
  Sun,
  Trash2,
} from 'lucide-react';
import { Sidebar, type NavSection } from './components/Sidebar';
import { TrackList } from './components/TrackList';
import { PlayerBar } from './components/PlayerBar';
import { QueueDrawer } from './components/QueueDrawer';
import { EqPanel } from './components/EqPanel';
import { LyricsDrawer } from './components/LyricsDrawer';
import { NowPlayingFull } from './components/NowPlayingFull';
import { ArtworkImg } from './components/ArtworkImg';
import { formatDuration, isTauriRuntime, musicApi } from './services/api';
import type {
  AlbumSummary,
  AppPreferences,
  ArtistSummary,
  AudioDeviceInfo,
  EqConfig,
  ListeningStats,
  LyricsResult,
  PlaybackStateSnapshot,
  Playlist,
  RecommendationMix,
  RemoteArtistResult,
  RemoteTrackResult,
  ScanSummary,
  Track,
  UnifiedSearchResults,
} from './types/music';

const DEFAULT_EQ: EqConfig = {
  enabled: false,
  preset: 'Flat',
  preampDb: 0,
  bassBoostDb: 0,
  bandsDb: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  normalizeVolume: false,
  playbackSpeed: 1.0,
  crossfadeMs: 0,
  balance: 0,
  mono: false,
};

const INITIAL_PLAYBACK: PlaybackStateSnapshot = {
  status: 'stopped',
  currentTrack: null,
  positionMs: 0,
  durationMs: 0,
  volume: 0.8,
  muted: false,
  buffering: false,
  bufferedBytes: 0,
  shuffle: false,
  repeat: 'off',
  queue: [],
  queueIndex: null,
  activeDevice: null,
  lastError: null,
  spectrum: [],
  dsp: DEFAULT_EQ,
};

const DEFAULT_PREFS: AppPreferences = {
  theme: 'dark',
  closeToTray: true,
  destroyWebviewOnTray: false,
  autostartWindows: false,
  lyricOffsetMs: 0,
};

const TRENDING_GENRES = ['All', 'Electronic', 'Hip-Hop/Rap', 'Rock', 'Pop', 'Ambient', 'Lo-Fi'];
const REGIONAL_LANGS = ['Kannada', 'Telugu', 'Hindi', 'Tamil', 'English'];

export function App() {
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [nav, setNav] = useState<NavSection>({ kind: 'home' });
  const [queueOpen, setQueueOpen] = useState(false);
  const [eqOpen, setEqOpen] = useState(false);
  const [lyricsOpen, setLyricsOpen] = useState(false);
  const [fullScreen, setFullScreen] = useState(false);
  const [miniMode, setMiniMode] = useState(false);

  const [tracks, setTracks] = useState<Track[]>([]);
  const [albums, setAlbums] = useState<AlbumSummary[]>([]);
  const [artists, setArtists] = useState<ArtistSummary[]>([]);
  const [playlists, setPlaylists] = useState<Playlist[]>([]);
  const [playlistTracks, setPlaylistTracks] = useState<Track[]>([]);
  const [likedTracks, setLikedTracks] = useState<Track[]>([]);
  const [recentTracks, setRecentTracks] = useState<Track[]>([]);
  const [mixes, setMixes] = useState<RecommendationMix[]>([]);
  const [watchedFolders, setWatchedFolders] = useState<string[]>([]);
  const [audioDevices, setAudioDevices] = useState<AudioDeviceInfo[]>([]);
  const [prefs, setPrefs] = useState<AppPreferences>(DEFAULT_PREFS);

  const [trendingGenre, setTrendingGenre] = useState('All');
  const [trendingTracks, setTrendingTracks] = useState<RemoteTrackResult[]>([]);
  const [regionalLang, setRegionalLang] = useState('Kannada');
  const [regionalStations, setRegionalStations] = useState<RemoteTrackResult[]>([]);
  const [listeningStats, setListeningStats] = useState<ListeningStats | null>(null);
  const [remoteArtist, setRemoteArtist] = useState<RemoteArtistResult | null>(null);
  const [remoteArtistTracks, setRemoteArtistTracks] = useState<RemoteTrackResult[]>([]);

  const [searchQuery, setSearchQuery] = useState('');
  const [searchHistory, setSearchHistory] = useState<string[]>([]);
  const [unifiedResults, setUnifiedResults] = useState<UnifiedSearchResults | null>(null);
  const [searchFilter, setSearchFilter] = useState<'all' | 'local' | 'online' | 'artists'>('all');
  const [libraryTab, setLibraryTab] = useState<'tracks' | 'albums' | 'artists'>('tracks');

  const [playback, setPlayback] = useState<PlaybackStateSnapshot>(INITIAL_PLAYBACK);
  const [lyrics, setLyrics] = useState<LyricsResult | null>(null);
  const [lyricsLoading, setLyricsLoading] = useState(false);
  const [loading, setLoading] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [lastScan, setLastScan] = useState<ScanSummary | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const searchInputRef = useRef<HTMLInputElement>(null);

  const refreshLibrary = useCallback(async () => {
    if (!isTauriRuntime()) return;
    setLoading(true);
    try {
      const [t, al, ar, pl, lk, rc, wf, dev, rec, sh, pf] = await Promise.all([
        musicApi.listTracks(),
        musicApi.listAlbums(),
        musicApi.listArtists(),
        musicApi.listPlaylists(),
        musicApi.listLikedTracks(),
        musicApi.listRecentlyPlayed(),
        musicApi.listWatchedFolders(),
        musicApi.listAudioDevices(),
        musicApi.getRecommendations(),
        musicApi.listSearchHistory(),
        musicApi.getPreferences(),
      ]);
      setTracks(t);
      setAlbums(al);
      setArtists(ar);
      setPlaylists(pl);
      setLikedTracks(lk);
      setRecentTracks(rc);
      setWatchedFolders(wf);
      setAudioDevices(dev);
      setMixes(rec);
      setSearchHistory(sh);
      setPrefs(pf);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refreshLibrary();
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    listen<PlaybackStateSnapshot>('player://tick', (event) => {
      setPlayback(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [refreshLibrary]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName;
      const isInput = tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
      if (e.ctrlKey && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setNav({ kind: 'search' });
        setTimeout(() => searchInputRef.current?.focus(), 50);
      } else if (e.ctrlKey && e.key.toLowerCase() === 'e') {
        e.preventDefault();
        setEqOpen((v) => !v);
      } else if (e.ctrlKey && e.key.toLowerCase() === 'l') {
        e.preventDefault();
        setLyricsOpen((v) => !v);
      } else if (e.ctrlKey && e.key.toLowerCase() === 'm') {
        e.preventDefault();
        setMiniMode((v) => !v);
      } else if (!isInput && e.code === 'Space' && isTauriRuntime()) {
        e.preventDefault();
        if (playback.status === 'playing') musicApi.pause();
        else musicApi.resume();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [playback.status]);

  // Fetch lyrics when lyrics drawer is open and track changes
  useEffect(() => {
    const cur = playback.currentTrack;
    if (!lyricsOpen || !cur || !isTauriRuntime()) return;
    setLyricsLoading(true);
    musicApi
      .getLyrics(cur.title, cur.artist, cur.album, Math.round(cur.durationMs / 1000))
      .then(setLyrics)
      .catch(() => setLyrics(null))
      .finally(() => setLyricsLoading(false));
  }, [lyricsOpen, playback.currentTrack?.title, playback.currentTrack?.artist]);

  useEffect(() => {
    if (nav.kind === 'playlist' && isTauriRuntime()) {
      musicApi.listPlaylistTracks(nav.id).then(setPlaylistTracks).catch((e) => setErrorMsg(String(e)));
    }
    if (nav.kind === 'explore' && isTauriRuntime()) {
      setLoading(true);
      Promise.all([
        musicApi
          .getAudiusTrending(trendingGenre === 'All' ? undefined : trendingGenre, 20, 0)
          .catch(() => [] as RemoteTrackResult[]),
        musicApi
          .getRegionalRadio(regionalLang)
          .catch(() => [] as RemoteTrackResult[]),
      ])
        .then(([tr, rb]) => {
          setTrendingTracks(tr);
          setRegionalStations(rb);
        })
        .finally(() => setLoading(false));
    }
    if (nav.kind === 'stats' && isTauriRuntime()) {
      musicApi.getListeningStats().then(setListeningStats).catch((e) => setErrorMsg(String(e)));
    }
    if (nav.kind === 'remote_artist' && isTauriRuntime()) {
      setLoading(true);
      musicApi
        .getAudiusArtistTracks(nav.userId)
        .then(([art, list]) => {
          setRemoteArtist(art);
          setRemoteArtistTracks(list);
        })
        .catch((e) => setErrorMsg(String(e)))
        .finally(() => setLoading(false));
    }
  }, [nav, trendingGenre, regionalLang]);

  // Unified debounced search
  useEffect(() => {
    if (nav.kind !== 'search') return;
    const handle = setTimeout(async () => {
      if (!searchQuery.trim()) {
        setUnifiedResults(null);
        return;
      }
      setLoading(true);
      try {
        if (isTauriRuntime()) {
          const res = await musicApi.searchUnified(searchQuery, true, true);
          setUnifiedResults(res);
          musicApi.listSearchHistory().then(setSearchHistory).catch(() => {});
        } else {
          const r = await fetch(
            `https://api.audius.co/v1/tracks/search?query=${encodeURIComponent(
              searchQuery
            )}&app_name=PulseWavePlayer&limit=15`
          );
          const json = r.ok ? await r.json() : { data: [] };
          setUnifiedResults({
            query: searchQuery,
            localTracks: [],
            remoteTracks: (json.data ?? []).map((t: any) => ({
              sourceKind: 'audius',
              externalId: t.id,
              title: t.title,
              artist: t.user?.name ?? 'Unknown Artist',
              album: null,
              durationMs: (t.duration ?? 0) * 1000,
              artworkUrl: t.artwork?.['480x480'] ?? t.artwork?.['150x150'] ?? null,
              streamUrl: `https://api.audius.co/v1/tracks/${t.id}/stream?app_name=PulseWavePlayer`,
              genre: t.genre ?? null,
              isStreamable: true,
            })),
            remoteArtists: [],
            remotePlaylists: [],
            providerStatuses: [{ provider: 'audius', available: r.ok, message: 'Public API' }],
          });
        }
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setLoading(false);
      }
    }, 280);
    return () => clearTimeout(handle);
  }, [searchQuery, nav.kind]);

  const handlePlayQueue = async (queue: Track[], startIndex: number) => {
    if (!isTauriRuntime()) return;
    try {
      await musicApi.playQueue(queue, startIndex);
      setPlayback(await musicApi.getPlaybackState());
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handlePlayRemote = async (item: RemoteTrackResult) => {
    if (!isTauriRuntime()) return;
    try {
      const resolvedUrl = await musicApi.resolveRemoteStreamUrl(item.sourceKind, item.externalId);
      const tempTrack: Track = {
        id: -1,
        sourceKind: item.sourceKind,
        externalId: item.externalId,
        filePath: resolvedUrl,
        fileHash: null,
        title: item.title,
        artist: item.artist,
        album: item.album ?? `${item.sourceKind.toUpperCase()} Stream`,
        albumArtist: null,
        genre: item.genre,
        year: null,
        trackNumber: null,
        discNumber: null,
        durationMs: item.durationMs,
        sampleRate: null,
        bitrate: null,
        codec: 'STREAM',
        artworkPath: item.artworkUrl,
        liked: false,
        playCount: 0,
        addedAt: 0,
        modifiedAt: 0,
      };
      await handlePlayQueue([tempTrack], 0);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleToggleLike = async (trackId: number) => {
    if (!isTauriRuntime() || trackId <= 0) return;
    try {
      await musicApi.toggleLikeTrack(trackId);
      await refreshLibrary();
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleAddFolder = async () => {
    if (!isTauriRuntime()) return;
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') {
      setScanning(true);
      try {
        const res = await musicApi.scanFolder(selected);
        setLastScan(res);
        await refreshLibrary();
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setScanning(false);
      }
    }
  };

  const handleCreatePlaylist = async () => {
    if (!isTauriRuntime()) return;
    const name = window.prompt('New playlist name:');
    if (!name?.trim()) return;
    try {
      const pl = await musicApi.createPlaylist(name.trim());
      await refreshLibrary();
      setNav({ kind: 'playlist', id: pl.id, name: pl.name });
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const updatePrefs = async (next: AppPreferences) => {
    setPrefs(next);
    if (isTauriRuntime()) {
      await musicApi.setPreferences(next).catch((e) => setErrorMsg(String(e)));
    }
  };

  const albumTracks = useMemo(() => {
    if (nav.kind !== 'album') return [];
    return tracks.filter(
      (t) => t.album === nav.album && (t.albumArtist ?? t.artist) === nav.artist
    );
  }, [nav, tracks]);

  const artistTracks = useMemo(() => {
    if (nav.kind !== 'artist') return [];
    return tracks.filter((t) => t.artist === nav.artist);
  }, [nav, tracks]);

  // Compact Mini-Player view
  if (miniMode) {
    const cur = playback.currentTrack;
    return (
      <div className="h-screen w-screen bg-zinc-950 text-zinc-100 flex items-center justify-between px-4 gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <ArtworkImg
            src={cur?.artworkPath ?? null}
            alt="cover"
            className="w-12 h-12 rounded-md object-cover shrink-0"
            iconClassName="w-5 h-5 text-zinc-600"
          />
          <div className="min-w-0">
            <div className="text-sm font-semibold truncate">{cur?.title ?? 'PulseWave Mini'}</div>
            <div className="text-xs text-zinc-400 truncate">{cur?.artist ?? 'Idle'}</div>
          </div>
        </div>
        <div className="flex items-center gap-2 shrink-0">
          <button
            onClick={() =>
              isTauriRuntime() &&
              (playback.status === 'playing' ? musicApi.pause() : musicApi.resume())
            }
            className="w-9 h-9 rounded-full bg-emerald-500 text-zinc-950 flex items-center justify-center"
          >
            {playback.status === 'playing' ? (
              <Pause className="w-4 h-4 fill-current" />
            ) : (
              <Play className="w-4 h-4 fill-current ml-0.5" />
            )}
          </button>
          <button
            onClick={() => setMiniMode(false)}
            title="Restore full view"
            className="p-2 rounded-md bg-zinc-900 text-zinc-300 hover:text-white"
          >
            <Maximize2 className="w-4 h-4" />
          </button>
        </div>
      </div>
    );
  }

  const isLight = prefs.theme === 'light';
  const isAmoled = prefs.theme === 'amoled';

  return (
    <div
      className={`h-screen w-screen flex flex-col ${
        isLight
          ? 'bg-zinc-100 text-zinc-900'
          : isAmoled
            ? 'bg-black text-zinc-100'
            : 'bg-zinc-950 text-zinc-100'
      }`}
    >
      <div className="flex-1 flex min-h-0">
        <Sidebar
          collapsed={sidebarCollapsed}
          onToggleCollapse={() => setSidebarCollapsed((c) => !c)}
          active={nav}
          onNavigate={setNav}
          playlists={playlists}
          onCreatePlaylist={handleCreatePlaylist}
        />

        <main
          className={`flex-1 overflow-y-auto p-6 ${
            isLight ? 'bg-zinc-50' : 'bg-gradient-to-b from-zinc-900/70 to-zinc-950'
          }`}
        >
          {(errorMsg || playback.lastError) && (
            <div className="mb-4 px-4 py-2.5 rounded-lg bg-red-950/60 border border-red-800/70 text-red-200 text-sm flex items-center justify-between">
              <span>{errorMsg ?? playback.lastError}</span>
              <button onClick={() => setErrorMsg(null)} className="text-xs underline ml-4">
                Dismiss
              </button>
            </div>
          )}

          {nav.kind === 'home' && (
            <div className="space-y-8">
              <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight">Welcome to PulseWave</h1>
                  <p className="text-sm text-zinc-400 mt-1">
                    Ad-free local &amp; authorized streaming player — {tracks.length} tracks indexed
                  </p>
                </div>
                <div className="flex items-center gap-2">
                  <button
                    onClick={() => {
                      const order: AppPreferences['theme'][] = ['dark', 'amoled', 'light'];
                      const next = order[(order.indexOf(prefs.theme) + 1) % order.length];
                      updatePrefs({ ...prefs, theme: next });
                    }}
                    title={`Theme: ${prefs.theme} (click to cycle)`}
                    className="px-2.5 py-2 rounded-lg bg-zinc-900/80 text-zinc-300 hover:text-white border border-zinc-800 inline-flex items-center gap-1.5 text-xs capitalize"
                  >
                    {isLight ? <Sun className="w-4 h-4" /> : <Moon className="w-4 h-4" />}
                    <span>{prefs.theme}</span>
                  </button>
                  <button
                    onClick={handleAddFolder}
                    disabled={scanning}
                    className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-emerald-500 text-zinc-950 text-sm font-semibold hover:bg-emerald-400 transition-colors disabled:opacity-50"
                  >
                    <FolderPlus className="w-4 h-4" />
                    {scanning ? 'Scanning...' : 'Add Music Folder'}
                  </button>
                </div>
              </div>

              {mixes.length > 0 && (
                <section>
                  <div className="flex items-center gap-2 mb-3">
                    <Sparkles className="w-4 h-4 text-emerald-400" />
                    <h2 className="text-lg font-semibold">Made For You</h2>
                  </div>
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    {mixes.map((mix) => (
                      <div
                        key={mix.id}
                        className="p-4 rounded-xl bg-zinc-900/70 border border-zinc-800/80 flex items-center justify-between gap-4"
                      >
                        <div className="min-w-0">
                          <div className="text-base font-semibold">{mix.title}</div>
                          <div className="text-xs text-zinc-400 mt-0.5">{mix.subtitle}</div>
                          <div className="text-[11px] text-emerald-400/90 mt-1.5">{mix.reason}</div>
                        </div>
                        <button
                          onClick={() => handlePlayQueue(mix.tracks, 0)}
                          className="p-3 rounded-full bg-emerald-500 text-zinc-950 hover:bg-emerald-400 shrink-0"
                          aria-label={`Play ${mix.title}`}
                        >
                          <Play className="w-4 h-4 fill-current" />
                        </button>
                      </div>
                    ))}
                  </div>
                </section>
              )}

              {albums.length > 0 && (
                <section>
                  <h2 className="text-lg font-semibold mb-3">Albums</h2>
                  <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                    {albums.slice(0, 10).map((al) => (
                      <button
                        key={`${al.album}-${al.artist}`}
                        onClick={() =>
                          setNav({ kind: 'album', album: al.album, artist: al.artist })
                        }
                        className="group p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors text-left"
                      >
                        <div className="aspect-square rounded-lg overflow-hidden mb-3">
                          <ArtworkImg
                            src={al.artworkPath}
                            alt={al.album}
                            className="w-full h-full object-cover"
                            iconClassName="w-10 h-10 text-zinc-600"
                          />
                        </div>
                        <div className="text-sm font-medium truncate">{al.album}</div>
                        <div className="text-xs text-zinc-400 truncate">{al.artist}</div>
                      </button>
                    ))}
                  </div>
                </section>
              )}

              <section>
                <h2 className="text-lg font-semibold mb-3">Recently Played</h2>
                <TrackList
                  tracks={recentTracks.slice(0, 10)}
                  currentTrackId={playback.currentTrack?.id}
                  loading={loading}
                  emptyMessage="No playback history yet. Add a folder and play a track."
                  onPlayTrack={handlePlayQueue}
                  onToggleLike={handleToggleLike}
                  onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                  onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                />
              </section>
            </div>
          )}

          {nav.kind === 'explore' && (
            <div className="space-y-6">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-2">
                  <Flame className="w-5 h-5 text-emerald-400" />
                  <h1 className="text-2xl font-bold">Explore Trending (Audius Public)</h1>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {TRENDING_GENRES.map((g) => (
                    <button
                      key={g}
                      onClick={() => setTrendingGenre(g)}
                      className={`px-3 py-1 rounded-full text-xs font-medium transition-colors ${
                        trendingGenre === g
                          ? 'bg-emerald-500 text-zinc-950'
                          : 'bg-zinc-900 text-zinc-300 hover:bg-zinc-800'
                      }`}
                    >
                      {g}
                    </button>
                  ))}
                </div>
              </div>

              {loading ? (
                <div className="space-y-2 animate-pulse">
                  {Array.from({ length: 6 }).map((_, i) => (
                    <div key={i} className="h-14 rounded-lg bg-zinc-900/70" />
                  ))}
                </div>
              ) : (
                <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                  {trendingTracks.map((item) => (
                    <div
                      key={item.externalId}
                      className="flex items-center justify-between p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors"
                    >
                      <div className="flex items-center gap-3 min-w-0">
                        {item.artworkUrl ? (
                          <img
                            src={item.artworkUrl}
                            alt={item.title}
                            className="w-11 h-11 rounded object-cover shrink-0"
                          />
                        ) : (
                          <div className="w-11 h-11 rounded bg-zinc-800 flex items-center justify-center shrink-0">
                            <Music2 className="w-4 h-4 text-zinc-500" />
                          </div>
                        )}
                        <div className="min-w-0">
                          <div className="text-sm font-medium truncate">{item.title}</div>
                          <div className="text-xs text-zinc-400 truncate">
                            {item.artist} {item.genre ? `• ${item.genre}` : ''}
                          </div>
                        </div>
                      </div>
                      <button
                        onClick={() => handlePlayRemote(item)}
                        className="p-2 rounded-full bg-emerald-500 text-zinc-950 hover:bg-emerald-400 shrink-0"
                        aria-label={`Play ${item.title}`}
                      >
                        <Play className="w-3.5 h-3.5 fill-current" />
                      </button>
                    </div>
                  ))}
                </div>
              )}

              <section className="pt-4 border-t border-zinc-800/70 space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2">
                    <Radio className="w-5 h-5 text-cyan-400" />
                    <h2 className="text-lg font-bold">Regional Live Radio (Radio Browser)</h2>
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {REGIONAL_LANGS.map((lang) => (
                      <button
                        key={lang}
                        onClick={() => setRegionalLang(lang)}
                        className={`px-3 py-1 rounded-full text-xs font-medium transition-colors ${
                          regionalLang === lang
                            ? 'bg-cyan-500 text-zinc-950'
                            : 'bg-zinc-900 text-zinc-300 hover:bg-zinc-800'
                        }`}
                      >
                        {lang}
                      </button>
                    ))}
                  </div>
                </div>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                  {regionalStations.map((st) => (
                    <div
                      key={st.externalId}
                      className="flex items-center justify-between p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors"
                    >
                      <div className="min-w-0">
                        <div className="text-sm font-medium truncate">{st.title}</div>
                        <div className="text-xs text-zinc-400 truncate">
                          {st.artist} • {st.album ?? regionalLang} • LIVE
                        </div>
                      </div>
                      <button
                        onClick={() => handlePlayRemote(st)}
                        className="p-2 rounded-full bg-cyan-500 text-zinc-950 hover:bg-cyan-400 shrink-0"
                        aria-label={`Play ${st.title}`}
                      >
                        <Play className="w-3.5 h-3.5 fill-current" />
                      </button>
                    </div>
                  ))}
                </div>
              </section>
            </div>
          )}

          {nav.kind === 'search' && (
            <div className="space-y-6">
              <div className="flex flex-wrap items-center gap-3">
                <div className="relative flex-1 min-w-[240px] max-w-xl">
                  <SearchIcon className="w-4 h-4 text-zinc-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                  <input
                    ref={searchInputRef}
                    type="text"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    placeholder="Search local & online tracks, artists, playlists..."
                    className="w-full pl-10 pr-4 py-2.5 rounded-full bg-zinc-900 border border-zinc-800 text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-emerald-500"
                  />
                </div>
                <div className="flex rounded-lg bg-zinc-900 p-1 border border-zinc-800">
                  {(['all', 'local', 'online', 'artists'] as const).map((f) => (
                    <button
                      key={f}
                      onClick={() => setSearchFilter(f)}
                      className={`px-3 py-1 rounded-md text-xs font-medium capitalize ${
                        searchFilter === f ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400'
                      }`}
                    >
                      {f}
                    </button>
                  ))}
                </div>
              </div>

              {!searchQuery && searchHistory.length > 0 && (
                <div className="flex flex-wrap items-center gap-2">
                  <span className="text-xs text-zinc-500">Recent:</span>
                  {searchHistory.map((q) => (
                    <button
                      key={q}
                      onClick={() => setSearchQuery(q)}
                      className="px-2.5 py-1 rounded-full bg-zinc-900 border border-zinc-800 text-xs text-zinc-300 hover:border-emerald-500"
                    >
                      {q}
                    </button>
                  ))}
                </div>
              )}

              {unifiedResults && (
                <div className="space-y-6">
                  <div className="flex flex-wrap gap-2">
                    {unifiedResults.providerStatuses.map((ps) => (
                      <span
                        key={ps.provider}
                        className={`text-[11px] px-2 py-0.5 rounded-full border ${
                          ps.available
                            ? 'bg-emerald-950/40 border-emerald-800/60 text-emerald-300'
                            : 'bg-amber-950/40 border-amber-800/60 text-amber-300'
                        }`}
                      >
                        {ps.provider}: {ps.message}
                      </span>
                    ))}
                  </div>

                  {(searchFilter === 'all' || searchFilter === 'local') &&
                    unifiedResults.localTracks.length > 0 && (
                      <section>
                        <h2 className="text-sm font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                          Local Library
                        </h2>
                        <TrackList
                          tracks={unifiedResults.localTracks}
                          currentTrackId={playback.currentTrack?.id}
                          onPlayTrack={handlePlayQueue}
                          onToggleLike={handleToggleLike}
                          onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                          onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                        />
                      </section>
                    )}

                  {(searchFilter === 'all' || searchFilter === 'artists') &&
                    unifiedResults.remoteArtists.length > 0 && (
                      <section>
                        <h2 className="text-sm font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                          Online Artists (Audius)
                        </h2>
                        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
                          {unifiedResults.remoteArtists.map((a) => (
                            <button
                              key={a.externalId}
                              onClick={() =>
                                setNav({
                                  kind: 'remote_artist',
                                  userId: a.externalId,
                                  name: a.name,
                                })
                              }
                              className="p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800 text-left"
                            >
                              <div className="text-sm font-semibold truncate">{a.name}</div>
                              <div className="text-xs text-zinc-400 mt-0.5">
                                {a.trackCount} tracks
                              </div>
                            </button>
                          ))}
                        </div>
                      </section>
                    )}

                  {(searchFilter === 'all' || searchFilter === 'online') &&
                    unifiedResults.remoteTracks.length > 0 && (
                      <section className="space-y-2">
                        <h2 className="text-sm font-semibold uppercase tracking-wider text-zinc-400">
                          Online Catalog (Audius &amp; Internet Archive)
                        </h2>
                        {unifiedResults.remoteTracks.map((item) => (
                          <div
                            key={`${item.sourceKind}-${item.externalId}`}
                            className="flex items-center justify-between p-3 rounded-lg bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors"
                          >
                            <div className="flex items-center gap-3 min-w-0">
                              {item.artworkUrl ? (
                                <img
                                  src={item.artworkUrl}
                                  alt={item.title}
                                  className="w-10 h-10 rounded object-cover shrink-0"
                                />
                              ) : (
                                <div className="w-10 h-10 rounded bg-zinc-800 flex items-center justify-center">
                                  <Globe className="w-4 h-4 text-zinc-500" />
                                </div>
                              )}
                              <div className="min-w-0">
                                <div className="text-sm font-medium truncate">{item.title}</div>
                                <div className="text-xs text-zinc-400 truncate">
                                  {item.artist} •{' '}
                                  <span className="uppercase text-[10px] text-emerald-400">
                                    {item.sourceKind}
                                  </span>
                                </div>
                              </div>
                            </div>
                            <div className="flex items-center gap-3">
                              <span className="text-xs text-zinc-400 tabular-nums">
                                {formatDuration(item.durationMs)}
                              </span>
                              <button
                                onClick={() => handlePlayRemote(item)}
                                className="p-2 rounded-full bg-emerald-500 text-zinc-950 hover:bg-emerald-400"
                                aria-label={`Play ${item.title}`}
                              >
                                <Play className="w-3.5 h-3.5 fill-current" />
                              </button>
                            </div>
                          </div>
                        ))}
                      </section>
                    )}
                </div>
              )}
            </div>
          )}

          {nav.kind === 'remote_artist' && (
            <div className="space-y-6">
              <div>
                <div className="text-xs uppercase tracking-wider text-emerald-400">
                  Audius Artist
                </div>
                <h1 className="text-2xl font-bold mt-1">{remoteArtist?.name ?? nav.name}</h1>
                {remoteArtist?.bio && (
                  <p className="text-xs text-zinc-400 mt-1 max-w-2xl">{remoteArtist.bio}</p>
                )}
              </div>
              <div className="space-y-2">
                {remoteArtistTracks.map((item) => (
                  <div
                    key={item.externalId}
                    className="flex items-center justify-between p-3 rounded-lg bg-zinc-900/60 hover:bg-zinc-800"
                  >
                    <div className="min-w-0">
                      <div className="text-sm font-medium truncate">{item.title}</div>
                      <div className="text-xs text-zinc-400">{formatDuration(item.durationMs)}</div>
                    </div>
                    <button
                      onClick={() => handlePlayRemote(item)}
                      className="p-2 rounded-full bg-emerald-500 text-zinc-950"
                    >
                      <Play className="w-3.5 h-3.5 fill-current" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          {nav.kind === 'library' && (
            <div className="space-y-6">
              <div className="flex items-center justify-between">
                <h1 className="text-2xl font-bold">Your Library</h1>
                <div className="flex gap-2">
                  {(['tracks', 'albums', 'artists'] as const).map((tab) => (
                    <button
                      key={tab}
                      onClick={() => setLibraryTab(tab)}
                      className={`px-3 py-1.5 rounded-full text-xs font-medium capitalize transition-colors ${
                        libraryTab === tab
                          ? 'bg-emerald-500 text-zinc-950'
                          : 'bg-zinc-900 text-zinc-300 hover:bg-zinc-800'
                      }`}
                    >
                      {tab}
                    </button>
                  ))}
                </div>
              </div>

              {libraryTab === 'tracks' && (
                <TrackList
                  tracks={tracks}
                  currentTrackId={playback.currentTrack?.id}
                  loading={loading}
                  emptyMessage="Your library is empty. Add a music folder in Settings or Home."
                  onPlayTrack={handlePlayQueue}
                  onToggleLike={handleToggleLike}
                  onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                  onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                />
              )}

              {libraryTab === 'albums' && (
                <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                  {albums.map((al) => (
                    <button
                      key={`${al.album}-${al.artist}`}
                      onClick={() =>
                        setNav({ kind: 'album', album: al.album, artist: al.artist })
                      }
                      className="p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors text-left"
                    >
                      <div className="aspect-square rounded-lg overflow-hidden mb-2">
                        <ArtworkImg
                          src={al.artworkPath}
                          alt={al.album}
                          className="w-full h-full object-cover"
                          iconClassName="w-10 h-10 text-zinc-600"
                        />
                      </div>
                      <div className="text-sm font-medium truncate">{al.album}</div>
                      <div className="text-xs text-zinc-400 truncate">{al.artist}</div>
                    </button>
                  ))}
                </div>
              )}

              {libraryTab === 'artists' && (
                <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                  {artists.map((ar) => (
                    <button
                      key={ar.artist}
                      onClick={() => setNav({ kind: 'artist', artist: ar.artist })}
                      className="p-4 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors text-left"
                    >
                      <div className="text-sm font-semibold truncate">{ar.artist}</div>
                      <div className="text-xs text-zinc-400 mt-1">
                        {ar.albumCount} albums • {ar.trackCount} tracks
                      </div>
                    </button>
                  ))}
                </div>
              )}

              <section className="pt-4 border-t border-zinc-800/70 space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="flex items-center gap-2">
                    <Radio className="w-5 h-5 text-cyan-400" />
                    <h2 className="text-lg font-bold">Regional Live Radio (Radio Browser)</h2>
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {REGIONAL_LANGS.map((lang) => (
                      <button
                        key={lang}
                        onClick={() => setRegionalLang(lang)}
                        className={`px-3 py-1 rounded-full text-xs font-medium transition-colors ${
                          regionalLang === lang
                            ? 'bg-cyan-500 text-zinc-950'
                            : 'bg-zinc-900 text-zinc-300 hover:bg-zinc-800'
                        }`}
                      >
                        {lang}
                      </button>
                    ))}
                  </div>
                </div>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                  {regionalStations.map((st) => (
                    <div
                      key={st.externalId}
                      className="flex items-center justify-between p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors"
                    >
                      <div className="min-w-0">
                        <div className="text-sm font-medium truncate">{st.title}</div>
                        <div className="text-xs text-zinc-400 truncate">
                          {st.artist} • {st.album ?? regionalLang} • LIVE
                        </div>
                      </div>
                      <button
                        onClick={() => handlePlayRemote(st)}
                        className="p-2 rounded-full bg-cyan-500 text-zinc-950 hover:bg-cyan-400 shrink-0"
                        aria-label={`Play ${st.title}`}
                      >
                        <Play className="w-3.5 h-3.5 fill-current" />
                      </button>
                    </div>
                  ))}
                </div>
              </section>
            </div>
          )}

          {nav.kind === 'recent' && (
            <div className="space-y-4">
              <h1 className="text-2xl font-bold">Recently Played</h1>
              <TrackList
                tracks={recentTracks}
                currentTrackId={playback.currentTrack?.id}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
              />
            </div>
          )}

          {nav.kind === 'liked' && (
            <div className="space-y-4">
              <h1 className="text-2xl font-bold">Liked Songs</h1>
              <TrackList
                tracks={likedTracks}
                currentTrackId={playback.currentTrack?.id}
                emptyMessage="No liked songs yet. Click the heart icon on any track."
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
              />
            </div>
          )}

          {nav.kind === 'playlist' && (
            <div className="space-y-4">
              <div className="flex items-center justify-between">
                <h1 className="text-2xl font-bold">{nav.name}</h1>
                <button
                  onClick={async () => {
                    if (!isTauriRuntime()) return;
                    await musicApi.deletePlaylist(nav.id);
                    await refreshLibrary();
                    setNav({ kind: 'library' });
                  }}
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-zinc-900 hover:bg-red-950 text-xs text-zinc-300 hover:text-red-200 border border-zinc-800"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  Delete Playlist
                </button>
              </div>
              <TrackList
                tracks={playlistTracks}
                currentTrackId={playback.currentTrack?.id}
                emptyMessage="This playlist is empty."
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
              />
            </div>
          )}

          {nav.kind === 'album' && (
            <div className="space-y-4">
              <div>
                <div className="text-xs uppercase tracking-wider text-zinc-400">Album</div>
                <h1 className="text-2xl font-bold mt-1">{nav.album}</h1>
                <p className="text-sm text-zinc-400">{nav.artist}</p>
              </div>
              <TrackList
                tracks={albumTracks}
                currentTrackId={playback.currentTrack?.id}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
              />
            </div>
          )}

          {nav.kind === 'artist' && (
            <div className="space-y-4">
              <div>
                <div className="text-xs uppercase tracking-wider text-zinc-400">Artist</div>
                <h1 className="text-2xl font-bold mt-1">{nav.artist}</h1>
              </div>
              <TrackList
                tracks={artistTracks}
                currentTrackId={playback.currentTrack?.id}
                onPlayTrack={handlePlayQueue}
                onToggleLike={handleToggleLike}
                onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
              />
            </div>
          )}

          {nav.kind === 'stats' && (
            <div className="space-y-6">
              <div className="flex items-center gap-2">
                <BarChart3 className="w-5 h-5 text-emerald-400" />
                <h1 className="text-2xl font-bold">Listening Statistics</h1>
              </div>
              {!listeningStats ? (
                <p className="text-sm text-zinc-400">
                  Play tracks in your local library to build real listening analytics.
                </p>
              ) : (
                <div className="space-y-6">
                  <div className="grid grid-cols-2 sm:grid-cols-4 gap-4">
                    <div className="p-4 rounded-xl bg-zinc-900/70 border border-zinc-800">
                      <div className="text-xs text-zinc-400">Total Plays</div>
                      <div className="text-2xl font-bold mt-1">{listeningStats.totalPlays}</div>
                    </div>
                    <div className="p-4 rounded-xl bg-zinc-900/70 border border-zinc-800">
                      <div className="text-xs text-zinc-400">Listening Time</div>
                      <div className="text-2xl font-bold mt-1">
                        {Math.round(listeningStats.totalListeningMs / 60000)} min
                      </div>
                    </div>
                    <div className="p-4 rounded-xl bg-zinc-900/70 border border-zinc-800">
                      <div className="text-xs text-zinc-400">Liked Tracks</div>
                      <div className="text-2xl font-bold mt-1">{listeningStats.likedCount}</div>
                    </div>
                    <div className="p-4 rounded-xl bg-zinc-900/70 border border-zinc-800">
                      <div className="text-xs text-zinc-400">Library Size</div>
                      <div className="text-2xl font-bold mt-1">{listeningStats.libraryTracks}</div>
                    </div>
                  </div>
                  {listeningStats.topArtists.length > 0 && (
                    <section>
                      <h2 className="text-sm font-semibold uppercase tracking-wider text-zinc-400 mb-2">
                        Top Artists
                      </h2>
                      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                        {listeningStats.topArtists.map(([artist, plays]) => (
                          <div
                            key={artist}
                            className="p-3 rounded-lg bg-zinc-900/60 border border-zinc-800 flex justify-between"
                          >
                            <span className="text-sm font-medium truncate">{artist}</span>
                            <span className="text-xs text-emerald-400">{plays} plays</span>
                          </div>
                        ))}
                      </div>
                    </section>
                  )}
                </div>
              )}
            </div>
          )}

          {nav.kind === 'settings' && (
            <div className="max-w-2xl space-y-6">
              <h1 className="text-2xl font-bold">Settings</h1>

              <section className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-3">
                <div className="flex items-center justify-between">
                  <div>
                    <h2 className="text-sm font-semibold">Music Library Folders</h2>
                    <p className="text-xs text-zinc-400">
                      Local folders indexed recursively into SQLite FTS5
                    </p>
                  </div>
                  <button
                    onClick={handleAddFolder}
                    disabled={scanning}
                    className="px-3 py-1.5 rounded-lg bg-emerald-500 text-zinc-950 text-xs font-semibold hover:bg-emerald-400"
                  >
                    {scanning ? 'Scanning...' : 'Scan Folder'}
                  </button>
                </div>
                {lastScan && (
                  <div className="text-xs text-emerald-400 bg-emerald-950/40 border border-emerald-900/60 rounded-lg p-2.5">
                    Scanned {lastScan.scannedFiles} files: +{lastScan.added} added,{' '}
                    {lastScan.updated} updated, {lastScan.skippedDuplicates} duplicates skipped.
                  </div>
                )}
                <ul className="space-y-1 text-xs text-zinc-300">
                  {watchedFolders.length === 0 ? (
                    <li className="text-zinc-500">No folders added yet.</li>
                  ) : (
                    watchedFolders.map((f) => (
                      <li key={f} className="px-2.5 py-1.5 rounded bg-zinc-950/60 font-mono">
                        {f}
                      </li>
                    ))
                  )}
                </ul>
              </section>

              <section className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-3">
                <h2 className="text-sm font-semibold">Audio Output Device (WASAPI)</h2>
                <select
                  value={playback.activeDevice ?? ''}
                  onChange={(e) =>
                    isTauriRuntime() &&
                    musicApi
                      .setAudioDevice(e.target.value || null)
                      .catch((err) => setErrorMsg(String(err)))
                  }
                  className="w-full px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-sm text-zinc-100"
                >
                  <option value="">System Default</option>
                  {audioDevices.map((d) => (
                    <option key={d.name} value={d.name}>
                      {d.name} {d.isDefault ? '(Default)' : ''}
                    </option>
                  ))}
                </select>
              </section>

              <section className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-3 text-sm">
                <h2 className="font-semibold">Windows &amp; Appearance</h2>
                <label className="flex items-center justify-between text-xs text-zinc-300">
                  <span>Close to system tray (keep background playback)</span>
                  <input
                    type="checkbox"
                    checked={prefs.closeToTray}
                    onChange={(e) => updatePrefs({ ...prefs, closeToTray: e.target.checked })}
                    className="accent-emerald-500"
                  />
                </label>
                <label className="flex items-center justify-between text-xs text-zinc-300">
                  <span>Destroy WebView on tray hide (reduces background RAM to ~30 MB)</span>
                  <input
                    type="checkbox"
                    checked={prefs.destroyWebviewOnTray}
                    onChange={(e) =>
                      updatePrefs({ ...prefs, destroyWebviewOnTray: e.target.checked })
                    }
                    className="accent-emerald-500"
                  />
                </label>
                <label className="flex items-center justify-between text-xs text-zinc-300">
                  <span>Start PulseWave automatically with Windows</span>
                  <input
                    type="checkbox"
                    checked={prefs.autostartWindows}
                    onChange={(e) =>
                      updatePrefs({ ...prefs, autostartWindows: e.target.checked })
                    }
                    className="accent-emerald-500"
                  />
                </label>
              </section>
            </div>
          )}
        </main>

        <QueueDrawer
          open={queueOpen}
          queue={playback.queue}
          currentIndex={playback.queueIndex}
          onClose={() => setQueueOpen(false)}
          onSelectIndex={(idx) => handlePlayQueue(playback.queue, idx)}
        />
        <EqPanel
          open={eqOpen}
          config={playback.dsp}
          onClose={() => setEqOpen(false)}
          onChange={(cfg) => {
            setPlayback((p) => ({ ...p, dsp: cfg }));
            if (isTauriRuntime()) musicApi.setDspConfig(cfg).catch((e) => setErrorMsg(String(e)));
          }}
          onSelectPreset={async (preset) => {
            const bands = isTauriRuntime()
              ? await musicApi.getEqPresetBands(preset)
              : [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            const next = { ...playback.dsp, enabled: true, preset, bandsDb: bands };
            setPlayback((p) => ({ ...p, dsp: next }));
            if (isTauriRuntime()) musicApi.setDspConfig(next).catch((e) => setErrorMsg(String(e)));
          }}
        />
        <LyricsDrawer
          open={lyricsOpen}
          loading={lyricsLoading}
          lyrics={lyrics}
          positionMs={playback.positionMs}
          offsetMs={prefs.lyricOffsetMs}
          onChangeOffset={(d) => updatePrefs({ ...prefs, lyricOffsetMs: prefs.lyricOffsetMs + d })}
          onClose={() => setLyricsOpen(false)}
        />
      </div>

      <NowPlayingFull
        open={fullScreen}
        state={playback}
        onClose={() => setFullScreen(false)}
        onTogglePlay={() =>
          isTauriRuntime() &&
          (playback.status === 'playing' ? musicApi.pause() : musicApi.resume())
        }
        onNext={() => isTauriRuntime() && musicApi.next()}
        onPrevious={() => isTauriRuntime() && musicApi.previous()}
        onSeek={(ms) => isTauriRuntime() && musicApi.seek(ms)}
      />

      <PlayerBar
        state={playback}
        queueOpen={queueOpen}
        eqOpen={eqOpen}
        lyricsOpen={lyricsOpen}
        onTogglePlay={() => {
          if (!isTauriRuntime()) return;
          if (playback.status === 'playing') musicApi.pause();
          else musicApi.resume();
        }}
        onNext={() => isTauriRuntime() && musicApi.next()}
        onPrevious={() => isTauriRuntime() && musicApi.previous()}
        onSeek={(ms) => isTauriRuntime() && musicApi.seek(ms)}
        onVolumeChange={(v) => isTauriRuntime() && musicApi.setVolume(v)}
        onToggleMute={() => isTauriRuntime() && musicApi.setMuted(!playback.muted)}
        onToggleShuffle={() => isTauriRuntime() && musicApi.toggleShuffle()}
        onCycleRepeat={() => isTauriRuntime() && musicApi.cycleRepeat()}
        onToggleQueue={() => setQueueOpen((q) => !q)}
        onToggleEq={() => setEqOpen((v) => !v)}
        onToggleLyrics={() => setLyricsOpen((v) => !v)}
        onOpenFull={() => setFullScreen(true)}
        onToggleMini={() => setMiniMode(true)}
      />
    </div>
  );
}

export default App;
