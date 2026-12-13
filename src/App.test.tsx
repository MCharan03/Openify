import '@testing-library/jest-dom/vitest';
import { describe, expect, it } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import App from './App';
import { formatDuration } from './services/api';

describe('PulseWave UI', () => {
  it('formats track durations cleanly', () => {
    expect(formatDuration(0)).toBe('0:00');
    expect(formatDuration(65000)).toBe('1:05');
    expect(formatDuration(245000)).toBe('4:05');
  });

  it('renders navigation sidebar and persistent player bar', () => {
    render(<App />);
    expect(screen.getByText('PulseWave')).toBeInTheDocument();
    expect(screen.getByText('Welcome to PulseWave')).toBeInTheDocument();
    expect(screen.getByLabelText('Play')).toBeInTheDocument();
  });

  it('switches to Search view and toggles Audius scope', () => {
    render(<App />);
    fireEvent.click(screen.getByText('Search'));
    expect(
      screen.getByPlaceholderText('Search songs, artists, albums, or genres...')
    ).toBeInTheDocument();
    fireEvent.click(screen.getByText('Audius Public'));
    expect(
      screen.getByText('Search Audius public catalog (unauthenticated, ad-free).')
    ).toBeInTheDocument();
  });
});
