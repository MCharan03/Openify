import { useEffect, useMemo, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';
import { Disc3, FolderPlus, Globe, Music2, Play, Search as SearchIcon, Trash2 } from 'lucide-react';
import { Sidebar, type NavSection } from './components/Sidebar';
import { TrackList } from './components/TrackList';
import { PlayerBar } from './components/PlayerBar';
import { QueueDrawer } from './components/QueueDrawer';
import { formatDuration, isTauriRuntime, musicApi, resolveArtworkSrc } from './services/api';
import type {
  AlbumSummary,
  ArtistSummary,
  AudioDeviceInfo,
  PlaybackStateSnapshot,
  Playlist,
  RemoteTrackResult,
  ScanSummary,
  Track,
} from './types/music';

const INITIAL_PLAYBACK: PlaybackStateSnapshot = {
  status: 'stopped',
  currentTrack: null,
  positionMs: 0,
  durationMs: 0,
  volume: 0.8,
  muted: false,
  shuffle: false,
  repeat: 'off',
  queue: [],
  queueIndex: null,
  activeDevice: null,
};

export function App() {
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [nav, setNav] = useState<NavSection>({ kind: 'home' });
  const [queueOpen, setQueueOpen] = useState(false);

  const [tracks, setTracks] = useState<Track[]>([]);
  const [albums, setAlbums] = useState<AlbumSummary[]>([]);
  const [artists, setArtists] = useState<ArtistSummary[]>([]);
  const [playlists, setPlaylists] = useState<Playlist[]>([]);
  const [playlistTracks, setPlaylistTracks] = useState<Track[]>([]);
  const [likedTracks, setLikedTracks] = useState<Track[]>([]);
  const [recentTracks, setRecentTracks] = useState<Track[]>([]);
  const [watchedFolders, setWatchedFolders] = useState<string[]>([]);
  const [audioDevices, setAudioDevices] = useState<AudioDeviceInfo[]>([]);

  const [searchQuery, setSearchQuery] = useState('');
  const [localSearchHits, setLocalSearchHits] = useState<Track[]>([]);
  const [audiusHits, setAudiusHits] = useState<RemoteTrackResult[]>([]);
  const [searchScope, setSearchScope] = useState<'local' | 'audius'>('local');
  const [libraryTab, setLibraryTab] = useState<'tracks' | 'albums' | 'artists'>('tracks');

  const [playback, setPlayback] = useState<PlaybackStateSnapshot>(INITIAL_PLAYBACK);
  const [loading, setLoading] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [lastScan, setLastScan] = useState<ScanSummary | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const refreshLibrary = async () => {
    if (!isTauriRuntime()) return;
    setLoading(true);
    try {
      const [t, al, ar, pl, lk, rc, wf, dev] = await Promise.all([
        musicApi.listTracks(),
        musicApi.listAlbums(),
        musicApi.listArtists(),
        musicApi.listPlaylists(),
        musicApi.listLikedTracks(),
        musicApi.listRecentlyPlayed(),
        musicApi.listWatchedFolders(),
        musicApi.listAudioDevices(),
      ]);
      setTracks(t);
      setAlbums(al);
      setArtists(ar);
      setPlaylists(pl);
      setLikedTracks(lk);
      setRecentTracks(rc);
      setWatchedFolders(wf);
      setAudioDevices(dev);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  };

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
  }, []);

  useEffect(() => {
    if (nav.kind === 'playlist' && isTauriRuntime()) {
      musicApi.listPlaylistTracks(nav.id).then(setPlaylistTracks).catch((e) => setErrorMsg(String(e)));
    }
  }, [nav]);

  useEffect(() => {
    if (nav.kind !== 'search') return;
    const handle = setTimeout(async () => {
      if (!searchQuery.trim()) {
        setLocalSearchHits([]);
        setAudiusHits([]);
        return;
      }
      if (searchScope === 'local') {
        if (isTauriRuntime()) {
          musicApi
            .searchLocalTracks(searchQuery)
            .then(setLocalSearchHits)
            .catch((e) => setErrorMsg(String(e)));
        }
      } else {
        setLoading(true);
        try {
          if (isTauriRuntime()) {
            const res = await musicApi.searchAudius(searchQuery, 20);
            setAudiusHits(res);
          } else {
            const url = `https://api.audius.co/v1/tracks/search?query=${encodeURIComponent(
              searchQuery
            )}&app_name=PulseWavePlayer&limit=20`;
            const r = await fetch(url);
            if (!r.ok) throw new Error(`Audius HTTP ${r.status}`);
            const json = await r.json();
            setAudiusHits(
              (json.data ?? []).map((t: any) => ({
                sourceKind: 'audius',
                externalId: t.id,
                title: t.title,
                artist: t.user?.name ?? 'Unknown Artist',
                album: null,
                durationMs: (t.duration ?? 0) * 1000,
                artworkUrl: t.artwork?.['480x480'] ?? t.artwork?.['150x150'] ?? null,
                streamUrl: `https://api.audius.co/v1/tracks/${t.id}/stream?app_name=PulseWavePlayer`,
                genre: t.genre ?? null,
                isStreamable: t.is_streamable ?? true,
              }))
            );
          }
        } catch (err) {
          setErrorMsg(String(err));
        } finally {
          setLoading(false);
        }
      }
    }, 250);
    return () => clearTimeout(handle);
  }, [searchQuery, searchScope, nav.kind]);

  const handlePlayQueue = async (queue: Track[], startIndex: number) => {
    if (!isTauriRuntime()) return;
    try {
      await musicApi.playQueue(queue, startIndex);
      const snap = await musicApi.getPlaybackState();
      setPlayback(snap);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handlePlayRemote = async (item: RemoteTrackResult) => {
    if (!isTauriRuntime()) return;
    const tempTrack: Track = {
      id: -1,
      sourceKind: 'audius',
      externalId: item.externalId,
      filePath: item.streamUrl,
      fileHash: null,
      title: item.title,
      artist: item.artist,
      album: item.album ?? 'Audius Stream',
      albumArtist: null,
      genre: item.genre,
      year: null,
      trackNumber: null,
      discNumber: null,
      durationMs: item.durationMs,
      sampleRate: null,
      bitrate: null,
      codec: 'MP3',
      artworkPath: item.artworkUrl,
      liked: false,
      playCount: 0,
      addedAt: 0,
      modifiedAt: 0,
    };
    await handlePlayQueue([tempTrack], 0);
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

  return (
    <div className="h-screen w-screen flex flex-col bg-zinc-950 text-zinc-100">
      <div className="flex-1 flex min-h-0">
        <Sidebar
          collapsed={sidebarCollapsed}
          onToggleCollapse={() => setSidebarCollapsed((c) => !c)}
          active={nav}
          onNavigate={setNav}
          playlists={playlists}
          onCreatePlaylist={handleCreatePlaylist}
        />

        <main className="flex-1 overflow-y-auto bg-gradient-to-b from-zinc-900/70 to-zinc-950 p-6">
          {errorMsg && (
            <div className="mb-4 px-4 py-2.5 rounded-lg bg-red-950/60 border border-red-800/70 text-red-200 text-sm flex items-center justify-between">
              <span>{errorMsg}</span>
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
                <button
                  onClick={handleAddFolder}
                  disabled={scanning}
                  className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-emerald-500 text-zinc-950 text-sm font-semibold hover:bg-emerald-400 transition-colors disabled:opacity-50"
                >
                  <FolderPlus className="w-4 h-4" />
                  {scanning ? 'Scanning...' : 'Add Music Folder'}
                </button>
              </div>

              {albums.length > 0 && (
                <section>
                  <h2 className="text-lg font-semibold mb-3">Albums</h2>
                  <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
                    {albums.slice(0, 10).map((al) => {
                      const art = resolveArtworkSrc(al.artworkPath);
                      return (
                        <button
                          key={`${al.album}-${al.artist}`}
                          onClick={() => setNav({ kind: 'album', album: al.album, artist: al.artist })}
                          className="group p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors text-left"
                        >
                          <div className="aspect-square rounded-lg bg-zinc-800 overflow-hidden mb-3 flex items-center justify-center">
                            {art ? (
                              <img src={art} alt={al.album} className="w-full h-full object-cover" />
                            ) : (
                              <Disc3 className="w-10 h-10 text-zinc-600" />
                            )}
                          </div>
                          <div className="text-sm font-medium truncate">{al.album}</div>
                          <div className="text-xs text-zinc-400 truncate">{al.artist}</div>
                        </button>
                      );
                    })}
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

          {nav.kind === 'search' && (
            <div className="space-y-6">
              <div className="flex flex-wrap items-center gap-3">
                <div className="relative flex-1 min-w-[240px] max-w-xl">
                  <SearchIcon className="w-4 h-4 text-zinc-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                  <input
                    type="text"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                    placeholder="Search songs, artists, albums, or genres..."
                    className="w-full pl-10 pr-4 py-2.5 rounded-full bg-zinc-900 border border-zinc-800 text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-emerald-500"
                  />
                </div>
                <div className="flex rounded-lg bg-zinc-900 p-1 border border-zinc-800">
                  <button
                    onClick={() => setSearchScope('local')}
                    className={`px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                      searchScope === 'local' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400'
                    }`}
                  >
                    Local Library
                  </button>
                  <button
                    onClick={() => setSearchScope('audius')}
                    className={`px-3 py-1.5 rounded-md text-xs font-medium inline-flex items-center gap-1.5 transition-colors ${
                      searchScope === 'audius' ? 'bg-zinc-800 text-emerald-400' : 'text-zinc-400'
                    }`}
                  >
                    <Globe className="w-3.5 h-3.5" />
                    Audius Public
                  </button>
                </div>
              </div>

              {searchScope === 'local' ? (
                <TrackList
                  tracks={localSearchHits}
                  currentTrackId={playback.currentTrack?.id}
                  loading={loading}
                  emptyMessage={
                    searchQuery ? 'No local matches found.' : 'Type to search your indexed library.'
                  }
                  onPlayTrack={handlePlayQueue}
                  onToggleLike={handleToggleLike}
                  onOpenAlbum={(album, artist) => setNav({ kind: 'album', album, artist })}
                  onOpenArtist={(artist) => setNav({ kind: 'artist', artist })}
                />
              ) : (
                <div className="space-y-2">
                  {audiusHits.length === 0 && !loading && (
                    <p className="text-sm text-zinc-500 py-8 text-center">
                      {searchQuery
                        ? 'No public Audius tracks matched.'
                        : 'Search Audius public catalog (unauthenticated, ad-free).'}
                    </p>
                  )}
                  {audiusHits.map((item) => (
                    <div
                      key={item.externalId}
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
                </div>
              )}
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
                  {albums.map((al) => {
                    const art = resolveArtworkSrc(al.artworkPath);
                    return (
                      <button
                        key={`${al.album}-${al.artist}`}
                        onClick={() => setNav({ kind: 'album', album: al.album, artist: al.artist })}
                        className="p-3 rounded-xl bg-zinc-900/60 hover:bg-zinc-800/80 transition-colors text-left"
                      >
                        <div className="aspect-square rounded-lg bg-zinc-800 overflow-hidden mb-2 flex items-center justify-center">
                          {art ? (
                            <img src={art} alt={al.album} className="w-full h-full object-cover" />
                          ) : (
                            <Disc3 className="w-10 h-10 text-zinc-600" />
                          )}
                        </div>
                        <div className="text-sm font-medium truncate">{al.album}</div>
                        <div className="text-xs text-zinc-400 truncate">{al.artist}</div>
                      </button>
                    );
                  })}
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
                    musicApi.setAudioDevice(e.target.value || null).catch((err) => setErrorMsg(String(err)))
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
      </div>

      <PlayerBar
        state={playback}
        queueOpen={queueOpen}
        onTogglePlay={() => {
          if (!isTauriRuntime()) return;
          if (playback.status === 'playing') {
            musicApi.pause();
          } else {
            musicApi.resume();
          }
        }}
        onNext={() => isTauriRuntime() && musicApi.next()}
        onPrevious={() => isTauriRuntime() && musicApi.previous()}
        onSeek={(ms) => isTauriRuntime() && musicApi.seek(ms)}
        onVolumeChange={(v) => isTauriRuntime() && musicApi.setVolume(v)}
        onToggleMute={() => isTauriRuntime() && musicApi.setMuted(!playback.muted)}
        onToggleShuffle={() => isTauriRuntime() && musicApi.toggleShuffle()}
        onCycleRepeat={() => isTauriRuntime() && musicApi.cycleRepeat()}
        onToggleQueue={() => setQueueOpen((q) => !q)}
      />
    </div>
  );
}

export default App;
