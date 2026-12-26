import { describe, expect, it, vi } from 'vitest';
import { act, render, screen } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import YouTubeSearch, { matchesVersion } from './YouTubeSearch';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

const candidate = (title: string, durationMs = 210000) => ({
  id: { videoId: 'testvideo01' }, snippet: { title, channelTitle: 'Fixture' }, durationMs,
});

describe('catalogue version selection', () => {
  it('sends only the settled query and surfaces quota refusal without a player', async () => {
    vi.useFakeTimers();
    const api = vi.mocked(invoke);
    api.mockRejectedValueOnce('Daily quota exceeded');
    const props = { tracks: [], play: vi.fn(), onVideo: vi.fn() };
    const view = render(<YouTubeSearch key="a" query="abc" {...props} />);
    try {
      await act(() => vi.advanceTimersByTimeAsync(900));
      view.rerender(<YouTubeSearch key="b" query="abc def" {...props} />);
      await act(() => vi.advanceTimersByTimeAsync(1201));
      expect(api).toHaveBeenCalledTimes(1);
      expect(api).toHaveBeenCalledWith('search_youtube', { query: 'abc def' });
      expect(screen.getByRole('status').textContent).toContain('Daily quota exceeded');
      expect(screen.queryByTitle('YouTube video player')).toBeNull();
    } finally {
      view.unmount();
      vi.useRealTimers();
    }
  });
  it('excludes unsolicited variants and short clips', () => {
    for (const version of ['#shorts', 'cover', 'choreography', 'remix', 'karaoke', 'live', 'slowed', 'reaction']) {
      expect(matchesVersion(candidate('Signal ' + version), 'Signal')).toBe(false);
    }
    expect(matchesVersion(candidate('Signal', 30000), 'Signal')).toBe(false);
    expect(matchesVersion(candidate('Signal (Official Audio)'), 'Signal')).toBe(true);
    expect(matchesVersion(candidate('Signal live'), 'Signal live')).toBe(true);
    expect(matchesVersion(candidate('Signal cover'), 'Signal discovery')).toBe(false);
    expect(matchesVersion(candidate('Signal #dance #challenge'), 'Signal')).toBe(false);
    expect(matchesVersion(candidate('Signal', 240000), 'Signal piano')).toBe(true);
    expect(matchesVersion({ ...candidate('Signal'), snippet: { title: 'Signal', channelTitle: 'Example_Piano' } }, 'Signal')).toBe(false);
  });
});
