# Development Setup

## Prerequisites
1. **Node.js** `v22.x` & **npm** `10.x` (Verified installed: `v22.23.1`, `10.9.8`)
2. **Git** `2.x` (Verified installed: `2.56.1.windows.2`)
3. **Microsoft Edge WebView2 Runtime** (Verified installed: `158.0.4370.61`)
4. **Rust (`rustup`) + `x86_64-pc-windows-msvc` toolchain**
5. **Microsoft Visual Studio C++ Build Tools** (`Desktop development with C++` / `Microsoft.VisualStudio.Workload.VCTools`)

## Installing Missing Rust / MSVC Prerequisites
If `rustc` or `cl.exe` is not yet installed in your environment:
1. Run the downloaded **Visual Studio Build Tools** installer (`vs_BuildTools.exe --wait --norestart --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`) and accept the UAC prompt.
2. From a standard Windows PowerShell/Terminal (without an intercepting HTTPS proxy), run:
   ```powershell
   rustup default stable-x86_64-pc-windows-msvc
   rustc --version
   cargo --version
   ```
3. Verify Tauri & Rust compilation:
   ```powershell
   cd D:\project\Own\MusicPlayer
   cargo test --manifest-path src-tauri/Cargo.toml
   npm run tauri dev
   ```
