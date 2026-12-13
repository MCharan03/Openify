import '@testing-library/jest-dom/vitest';
import { describe, expect, it } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import App from './App';
import { formatDuration } from './services/api';

describe('PulseWave Phase 2 UI', () => {
  it('formats track durations cleanly', () => {
    expect(formatDuration(0)).toBe('0:00');
    expect(formatDuration(65000)).toBe('1:05');
    expect(formatDuration(245000)).toBe('4:05');
  });

  it('renders navigation sidebar, Explore, and persistent player bar', () => {
    render(<App />);
    expect(screen.getByText('PulseWave')).toBeInTheDocument();
    expect(screen.getByText('Explore')).toBeInTheDocument();
    expect(screen.getByText('Welcome to PulseWave')).toBeInTheDocument();
    expect(screen.getByLabelText('Play')).toBeInTheDocument();
  });

  it('opens Equalizer and Lyrics drawers and Mini-Player mode', () => {
    render(<App />);
    fireEvent.click(screen.getByLabelText('Toggle equalizer'));
    expect(screen.getByText('Audio DSP & Equalizer')).toBeInTheDocument();

    fireEvent.click(screen.getByLabelText('Toggle lyrics'));
    expect(screen.getByText('Lyrics')).toBeInTheDocument();

    fireEvent.click(screen.getByLabelText('Toggle mini player'));
    expect(screen.getByText('PulseWave Mini')).toBeInTheDocument();
  });

  it('switches to Unified Search view', () => {
    render(<App />);
    fireEvent.click(screen.getByText('Search'));
    expect(
      screen.getByPlaceholderText('Search local & online tracks, artists, playlists...')
    ).toBeInTheDocument();
  });
});
