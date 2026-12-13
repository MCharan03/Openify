export type SourceKind = 'local' | 'audius' | 'opensubsonic' | 'jellyfin' | 'internet_archive';

export type RepeatMode = 'off' | 'all' | 'one';

export type PlaybackStatus = 'stopped' | 'playing' | 'paused';

export interface Track {
  id: number;
  sourceKind: string;
  externalId: string | null;
  filePath: string;
  fileHash: string | null;
  title: string;
  artist: string;
  album: string;
  albumArtist: string | null;
  genre: string | null;
  year: number | null;
  trackNumber: number | null;
  discNumber: number | null;
  durationMs: number;
  sampleRate: number | null;
  bitrate: number | null;
  codec: string | null;
  artworkPath: string | null;
  liked: boolean;
  playCount: number;
  addedAt: number;
  modifiedAt: number;
}

export interface AlbumSummary {
  album: string;
  artist: string;
  year: number | null;
  trackCount: number;
  durationMs: number;
  artworkPath: string | null;
}

export interface ArtistSummary {
  artist: string;
  albumCount: number;
  trackCount: number;
  artworkPath: string | null;
}

export interface Playlist {
  id: number;
  name: string;
  description: string | null;
  trackCount: number;
  createdAt: number;
}

export interface PlaybackStateSnapshot {
  status: PlaybackStatus;
  currentTrack: Track | null;
  positionMs: number;
  durationMs: number;
  volume: number;
  muted: boolean;
  shuffle: boolean;
  repeat: RepeatMode;
  queue: Track[];
  queueIndex: number | null;
  activeDevice: string | null;
}

export interface AudioDeviceInfo {
  name: string;
  isDefault: boolean;
}

export interface ScanSummary {
  folder: string;
  scannedFiles: number;
  added: number;
  updated: number;
  skippedDuplicates: number;
  errors: number;
}

export interface RemoteTrackResult {
  sourceKind: SourceKind;
  externalId: string;
  title: string;
  artist: string;
  album: string | null;
  durationMs: number;
  artworkUrl: string | null;
  streamUrl: string;
  genre: string | null;
  isStreamable: boolean;
}
