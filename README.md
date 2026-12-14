# MLanuch

Ultra-lightweight Windows application & system settings launcher written in pure Rust + native Win32 API (zero Electron, zero .NET, zero WebView, zero GPU runtime overhead).

## Why MLanuch?

- **Tiny memory footprint**: Pure native Win32 GDI + minimal dependencies (`pinyin` + `windows-sys`). Automatically trims working set when hidden to background.
- **Instant startup**: Scans Windows Start Menu shortcuts + built-in `ms-settings:` URIs + system commands + inline calculator.
- **Chinese Pinyin & Fuzzy Search**: Supports Chinese characters, full Pinyin (`lanya`), Pinyin initials (`ly`), English keywords (`bluetooth`), and frequency-based ranking.
- **Zero local build required**: Built, tested, and packaged automatically on GitHub Actions (`windows-latest`).

## Features (MVP)

- **`Alt + Space`**: Global hotkey to show/hide the launcher from anywhere (`Esc` or clicking outside hides it).
- **App Launcher**: Scans Start Menu shortcuts (`.lnk`, `.exe`, `.url`) and filters out uninstallers/help links.
- **Windows Settings**: 40+ built-in `ms-settings:` shortcuts & classic system tools (`services.msc`, `taskmgr`, `regedit`, `devmgmt.msc`, `control`, etc.).
- **Inline Calculator**: Type `=128*32+16` or `=(100+50)/3` and press `Enter` to copy the result to clipboard.
- **System Actions**: `lock` (锁屏), `sleep` (睡眠), `restart` (重启), `shutdown` (关机), `reload` (刷新软件索引), `exit` (退出 MLanuch).
- **Usage Learning**: Remembers launch frequency in `%APPDATA%\MLanuch\usage.tsv` so your most-used items always rank first.

## Download

Download the latest `MLanuch.exe` from the **GitHub Actions** artifacts or **Releases** page.
