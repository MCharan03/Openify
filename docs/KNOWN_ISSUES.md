# Known Issues & Notes — Phase 1

1. **`cargo audit` Advisory DB Download Blocked in Agent Sandbox**:
   - `cargo audit --file src-tauri/Cargo.lock` failed to clone `https://github.com/RustSec/advisory-db.git` inside the agent shell (`invalid peer certificate: UnknownIssuer` via sandbox proxy). Run `cargo audit --file src-tauri/Cargo.lock` in your standard Windows terminal to complete the RustSec check.
2. **Sandbox Proxy TLS with `reqwest` (`rustls-tls`)**:
   - Inside the agent shell, `HTTPS_PROXY` intercepts TLS with a local CA not in `webpki-roots`; Windows SChannel (`Invoke-RestMethod`) and regular user terminals without the sandbox proxy connect to `api.audius.co` normally.
3. **Phase 2 Deferred Enhancements**:
   - `notify` live filesystem watcher, `rubato` sinc resampler, `souvlaki` Windows SMTC integration, and destroying the WebView on close-to-tray (to drop background RAM from `392 MB` WS to `~30 MB` WS) are prepared in `Cargo.toml` for Phase 2.
4. **Screenshot DPI Crop**:
   - `docs/screenshots/pulsewave-home.png` was captured via `PrintWindow` without process DPI-awareness on the PowerShell capture helper, clipping the right/bottom ~20% of the `1280x820` window at 125% Windows display scaling.
