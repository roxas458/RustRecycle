# RustRecycle

A lightweight, open-source Windows Recycle Bin alternative written in Rust.

## 0.1.0 — Native Shell Integration & UI Overhaul

Development snapshot. The application currently contains a native Shell COM enumeration prototype, item selection, filtering, sorting, a details panel, context actions, keyboard shortcuts, configurable periodic refresh, theme/language preferences and persisted UI settings.

Important limitations: native item restore/delete verbs, shell icon extraction, image previews, collision handling and all Windows COM bindings remain unverified on a Windows machine. The details panel is metadata-only; it does not yet render image previews. UI preferences are persisted through eframe storage when the host provides persistence storage.

## Manual build

Windows 10/11 x64, stable Rust, MSVC build tools.

    cargo build --release
    cargo test

No automatic build workflow is configured. No automated builds were run for this change.

Use a disposable Windows VM and test files before trying permanent deletion or restore operations.

## Architecture

- model: formatting and shared data types
- shell: Windows Shell operations
- items: Recycle Bin enumeration and item actions
- ui: egui desktop interface

MIT license.
