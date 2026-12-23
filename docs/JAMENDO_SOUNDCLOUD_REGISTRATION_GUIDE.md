# Free Music Provider Registration & Setup Guide (Zero-Cost Strategy)

PulseWave never bundles private credentials or paid API keys. Use the free official registration steps below to unlock optional authorized providers inside **Settings -> Connected Services** and **Settings -> Cloud Recs & Privacy**.

## 1. Jamendo (Free Non-Commercial Creative Commons API — 500k+ Indie Tracks)
1. Visit [https://devportal.jamendo.com/](https://devportal.jamendo.com/) and create a free developer account.
2. Click **Create a new application** (select **Non-Commercial** tier; ~35,000 requests/month free).
3. Copy your **Client ID** (`client_id`).
4. Paste it into PulseWave under **Settings -> Connected Services -> Jamendo Client ID** (or set environment variable `PULSEWAVE_JAMENDO_CLIENT_ID`).

## 2. ListenBrainz (Free Scrobbling & Personalized Radio)
1. Sign up for free at [https://listenbrainz.org/](https://listenbrainz.org/).
2. Open **Settings -> Profile** on ListenBrainz and copy your **User Token**.
3. In PulseWave, open **Settings -> Cloud Recs & Privacy**, toggle **Enable ListenBrainz + MusicBrainz Cloud Discovery**, and optionally paste your username and token for opt-in scrobbling (submitted only after playing >= 50% of track or 4 minutes).

## 3. Navidrome / OpenSubsonic (Free Self-Hosted Personal Library)
1. Run Navidrome (`https://www.navidrome.org/`) on your PC, NAS, or home server pointing at your own music files.
2. Compute `token = md5(password + salt)` for a random `salt` string.
3. Enter **Server URL**, **Username**, **Token**, and **Salt** under **Settings -> Connected Services**.

## 4. Jellyfin (Free Self-Hosted Media Server)
1. Open your Jellyfin Admin Dashboard -> **API Keys** -> **+** to generate an API key.
2. Enter **Jellyfin Server URL** and **API Key** under **Settings -> Connected Services**.

## 5. SoundCloud (Note: Requires Artist Pro)
New SoundCloud API registrations currently require a paid **SoundCloud Artist Pro** subscription (`https://soundcloud.com/you/apps`). Because PulseWave follows a zero-cost strategy, SoundCloud remains disabled by default unless you already hold an authorized Artist Pro Client ID.
