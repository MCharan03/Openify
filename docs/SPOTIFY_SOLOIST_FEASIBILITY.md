# Spotify Soloist & December 2026 Policy Feasibility — PulseWave Phase 5.1

**Investigation Date:** 2026-12-15

## 1. Spotify December 2026 Policy Tiers
Spotify replaced its legacy app model with three formal tiers:
1. **Personal Tier** (replaces Development Mode): Non-commercial hobby/learning use only. Requires the developer to hold **Spotify Premium**, caps access at **5 allowlisted users** (+ owner), and shares account-wide quotas.
2. **Business Tier** (replaces Extended Quota): Removed the 250k MAU floor, but requires **registered business Know Your Business (KYB)** verification.
3. **Partner Tier**: Invitation-only for strategic/hardware partners.

Additionally, endpoints deprecated in Nov 2024 (`/v1/recommendations`, `/v1/audio-features`, `/v1/audio-analysis`, `/v1/artists/{id}/related-artists`, editorial browse playlists) remain unavailable to new Personal-tier apps.

## 2. Spotify Soloist Evaluation
- **What It Is:** Official Spotify headless CLI playback client (`soloist.exe` on x86_64 Windows using WASAPI, Linux, and macOS Apple Silicon).
- **Interfaces:** `--ws 127.0.0.1:0` local WebSocket server for playback events/control (`play`, `pause`, `seek`, `volume`, `queue`) and `soloist ctl` CLI.
- **Requirements & Constraints:**
  - Requires a **Spotify Premium** account to generate a Spotify Soloist API Key in the Developer Dashboard.
  - Builds have a **90-day security expiry** requiring periodic manual updates.
  - Intended strictly for **personal-use experimentation**.
  - **Cannot be bundled or redistributed** inside PulseWave's release package.

## 3. PulseWave Compliance Decision
Per **M5.1.1**, PulseWave `2.0.0-alpha.1` **does not bundle Spotify Soloist** and **does not ship a public multi-user Spotify integration**, keeping PulseWave 100% compliant with Spotify's Personal/Business/Partner terms.
