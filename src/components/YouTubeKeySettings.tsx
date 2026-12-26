import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';

type Source = 'windows' | 'environment' | 'missing';

export default function YouTubeKeySettings() {
  const [source, setSource] = useState<Source>();
  const [busy, setBusy] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [message, setMessage] = useState('');

  useEffect(() => {
    void invoke<Source>('youtube_key_status').then(setSource).catch(() =>
      setMessage('Could not check Windows Credential Manager.'));
  }, []);

  async function run(action: 'save' | 'validate' | 'remove') {
    setBusy(true);
    setConfirm(false);
    setMessage(action === 'save' ? 'Enter the key in the Windows password field.' :
      action === 'validate' ? 'Checking YouTube access…' : 'Removing saved key…');
    try {
      await invoke(action + '_youtube_key');
      setSource(await invoke<Source>('youtube_key_status'));
      setMessage({
        save: 'YouTube accepted the key. Saved in Windows Credential Manager.',
        validate: 'YouTube accepted the active key.',
        remove: 'Saved key removed.',
      }[action]);
    } catch (error) {
      setMessage(typeof error === 'string' ? error : 'YouTube key operation failed.');
    } finally {
      setBusy(false);
    }
  }

  const button = 'pw-glass-pill pw-focus-ring rounded-full px-4 py-2 font-semibold disabled:opacity-50';
  return <section aria-label="YouTube Data API" className="pw-glass-card rounded-3xl p-5 space-y-3 text-sm">
    <h2 className="font-bold">YouTube Data API</h2>
    <p>{source === 'windows' ? 'Using Windows Credential Manager' :
      source === 'environment' ? 'Using an environment variable' :
      source === 'missing' ? 'No key configured' : 'Checking key storage…'}</p>
    <p style={{ color: 'var(--pw-text-secondary)' }}>
      Enter your API key in the Windows password field. Saving and validating each use one YouTube search request.
    </p>
    <div className="flex flex-wrap gap-2">
      {confirm ? <>
        <p className="w-full">Remove the saved key? An environment key will take over if available.</p>
        <button className={button} onClick={() => void run('remove')}>Confirm removal</button>
        <button className={button} onClick={() => setConfirm(false)}>Cancel</button>
      </> : <>
        <button className={button} disabled={busy} onClick={() => void run('save')}>
          {source === 'windows' ? 'Replace key' : 'Add key'}
        </button>
        {source && source !== 'missing' && <button className={button} disabled={busy}
          onClick={() => void run('validate')}>Validate key</button>}
        {source === 'windows' && <button className={button} disabled={busy}
          onClick={() => setConfirm(true)}>Remove key</button>}
      </>}
    </div>
    {message && <p role="status">{message}</p>}
  </section>;
}
