import '@testing-library/jest-dom/vitest';
import { describe, expect, it } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import App from './App';
import { formatDuration } from './services/api';
import { DEFAULT_SOFT_LIGHT_PALETTE, DynamicThemeEngine } from './services/dynamicThemeEngine';

describe('PulseWave 2.0 Soft Light Dynamic Glass UI', () => {
  it('formats track durations cleanly', () => {
    expect(formatDuration(0)).toBe('0:00');
    expect(formatDuration(65000)).toBe('1:05');
    expect(formatDuration(245000)).toBe('4:05');
  });

  it('renders Soft Light Dynamic Glass shell, TitleBar, Sidebar, and PlayerBar', () => {
    render(<App />);
    expect(screen.getByText('PulseWave')).toBeInTheDocument();
    expect(screen.getByText('2.0 Alpha · Glass')).toBeInTheDocument();
    expect(screen.getByText('Explore')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Made for you' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Search music' }));
    expect(screen.getByRole('button', { name: /^all$/i })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByLabelText('Play')).toBeInTheDocument();
  });

  it('opens Equalizer, Lyrics, and Mini-Player modes', () => {
    render(<App />);
    fireEvent.click(screen.getByLabelText('Toggle equalizer'));
    expect(screen.getByText('Audio DSP & EQ')).toBeInTheDocument();

    fireEvent.click(screen.getByLabelText('Toggle lyrics'));
    expect(screen.getByText('Lyrics')).toBeInTheDocument();

    fireEvent.click(screen.getByLabelText('Mini player'));
    expect(screen.getByText('PulseWave Mini')).toBeInTheDocument();
  });

  it('switches to Unified Search view and renders global search bar', () => {
    render(<App />);
    fireEvent.click(screen.getByText('Search'));
    expect(screen.getByText('Search music')).toBeInTheDocument();
    expect(screen.queryByTitle('YouTube video player')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'videos' }));
    expect(screen.getByText('YouTube videos')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'songs' }));
    expect(screen.getByText('Search music')).toBeInTheDocument();
    expect(screen.getByLabelText('Global music search')).toBeInTheDocument();
  });

  it('applies DynamicThemeEngine tokens and low-performance fallback', () => {
    DynamicThemeEngine.applyAppearance(DEFAULT_SOFT_LIGHT_PALETTE, {
      theme: 'soft-light-glass',
      closeToTray: true,
      destroyWebviewOnTray: false,
      autostartWindows: false,
      lyricOffsetMs: 0,
      glassIntensity: 0.8,
      glassProfile: 'balanced',
      dynamicColors: true,
      transparency: 0.8,
      animationIntensity: 'normal',
      batterySaver: false,
      lowPerformanceMode: true,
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
    });
    expect(document.documentElement.getAttribute('data-theme')).toBe('soft-light-glass');
    expect(document.documentElement.getAttribute('data-glass-profile')).toBe('eco');
    expect(document.documentElement.getAttribute('data-low-perf')).toBe('true');
    expect(document.documentElement.style.getPropertyValue('--pw-glass-blur')).toBe('0px');
  });

  it('uses the Burgundy Rose accent and switches light/dark from the glass control', async () => {
    expect(DEFAULT_SOFT_LIGHT_PALETTE.primaryAccent).toBe('#702B40');
    render(<App />);
    const themeSwitch = screen.getByRole('switch');
    expect(themeSwitch).toHaveAttribute('aria-checked', 'false');
    fireEvent.click(themeSwitch);
    expect(screen.getByRole('switch')).toHaveAttribute('aria-checked', 'true');
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('dark'));
  });
});
