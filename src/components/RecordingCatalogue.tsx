import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { Track } from '../types/music';
import { formatDuration } from '../services/api';
import { Disc3, Play } from 'lucide-react';

type Recording = {
  mbid: string;
  title: string;
  artist: string;
  album: string;
  durationMs: number;
  isrcs: string[];
};
type Row = { recording: Recording; source: Track | null; manual: boolean };

export default function RecordingCatalogue({ query, tracks, play }: {
  query: string;
  tracks: Track[];
  play: (list: Track[], index: number) => Promise<void>;
}) {
  const [rows, setRows] = useState<Row[]>([]);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('');
  const [editing, setEditing] = useState('');
  const [filter, setFilter] = useState('');

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setStatus('');
    try { await action(); }
    catch (err) { setStatus(String(err)); }
    finally { setBusy(false); }
  }

  function load() {
    void run(async () => {
      const data = await invoke<Row[]>('search_recordings', { query });
      setRows(data);
      if (!data.length) setStatus('No catalogue recordings found for this search.');
    });
  }

  function select(recording: Recording, correction?: number) {
    void run(async () => {
      const resolved = await invoke<Row>('choose_recording', { recording, correction });
      setRows(old => old.map(row => row.recording.mbid === recording.mbid ? resolved : row));
      setEditing('');
      if (correction !== undefined) setStatus(correction ? 'Recording linked.' : 'Automatic matching restored.');
      else if (resolved.source) await play([resolved.source], 0);
      else setStatus('This recording has no available library source.');
    });
  }

  return <section className="pw-glass-card rounded-3xl p-5 space-y-3" aria-label="Recording catalogue">
    <div className="flex items-center flex-wrap justify-between gap-3">
      <div>
        <h2 className="font-bold">Recording catalogue</h2>
        <p className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>MusicBrainz metadata · Playback from your indexed audio</p>
      </div>
      <button className="pw-focus-ring pw-glass-pill rounded-full px-4 py-2 text-sm" disabled={busy}
        onClick={load}>{busy ? 'Checking…' : rows.length ? 'Refresh matches' : 'Find recordings'}</button>
    </div>
    {status && <p role="status">{status}</p>}
    {rows.map(({ recording: r, source, manual }) => <article key={r.mbid}
      className="flex items-center flex-wrap gap-3 py-3 border-t border-[var(--pw-border-subtle)]">
      <Disc3 aria-hidden className="w-8 h-8" style={{ color: 'var(--pw-accent)' }} />
      <div className="flex-1 min-w-40">
        <strong className="block truncate">{r.title}</strong>
        <div className="text-sm truncate">{r.artist}{r.album && ' · ' + r.album}</div>
        <div className="text-xs" style={{ color: 'var(--pw-text-secondary)' }}>
          {r.durationMs > 0 && formatDuration(r.durationMs) + ' · '}
          {source ? manual ? 'Your source' : 'Library match' : 'Metadata only'}
        </div>
      </div>
      <button disabled={busy} className="pw-focus-ring text-sm" onClick={() => {
        setEditing(editing === r.mbid ? '' : r.mbid);
        setFilter(r.title);
      }}>Match source</button>
      {source && <button disabled={busy} className="pw-focus-ring rounded-full p-3 bg-[var(--pw-accent)] text-[var(--pw-on-accent)]"
        aria-label={'Play ' + r.title} onClick={() => select(r)}><Play className="w-4 h-4 fill-current" /></button>}
      {editing === r.mbid && <div className="w-full space-y-2">
        <input className="pw-focus-ring px-3 py-2 rounded-xl w-full bg-[var(--pw-surface-pill)]"
          aria-label="Filter library recordings" value={filter} onChange={e => setFilter(e.target.value)} />
        {tracks.filter(t => t.sourceKind === 'local' && (t.title + ' ' + t.artist).toLowerCase().includes(filter.toLowerCase()))
          .slice(0, 20).map(t => <button key={t.id} disabled={busy} className="pw-focus-ring block text-sm text-left py-1"
            onClick={() => select(r, t.id)}>{t.title} · {t.artist} · {t.album} · {formatDuration(t.durationMs)}</button>)}
        <button disabled={busy} className="pw-focus-ring text-sm underline" onClick={() => select(r, 0)}>Restore automatic matching</button>
      </div>}
    </article>)}
  </section>;
}
