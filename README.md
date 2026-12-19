# NanoGram

Lightweight, interactive Telegram client prototype.

## Features
- **Ghost Mode**: Customizable status (read/typing/online) with one-click toggles.
- **Extended History**: Live mock-backend with simulated edited and deleted messages.
- **Split View**: Multi-pane chat navigation.
- **Command Palette**: Ctrl+K quick-access for all system actions.
- **Custom Themes**: Live CSS injection.
- **ByeDPI Integration**: Built-in DPI bypass architecture.

## Stack
- **Frontend**: Tauri v2, React, TypeScript, Tailwind CSS, Bun.
- **Backend**: Rust, in-memory mock-data (Tauri State).
- **CI/CD**: GitHub Actions automated build pipeline.

## Build
The project is built automatically via GitHub Actions on every push.
