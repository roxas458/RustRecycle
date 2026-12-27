# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Native Windows Shell & Preview Integration

Development snapshot: Shell COM enumeration and item verbs, conservative restore destination preflight, asynchronous Shell thumbnails with icon fallback for the details panel, settings dialog, periodic refresh, search, sorting, selection and virtualized table rows.

The native APIs and UI have not been compiled or tested on Windows. Collision handling currently refuses detected existing destinations; rename/replace choices and race-free handling are not implemented. Per-row native icons, complete localization and performance measurements are pending. Test only with disposable files in a Windows VM.

Manual build: cargo build --release; cargo test. No automated builds configured or run.
