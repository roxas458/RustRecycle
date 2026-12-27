# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Native Runtime Stabilization & Visual Polish

Development snapshot: native Shell enumeration and item verbs, conservative restore preflight, asynchronous preview and visible-row icon loading, bounded 256-entry icon cache, custom window icon, selection styling, virtualized table, settings persistence and periodic refresh. Destructive controls are disabled while a confirmation or operation is active.

Not yet verified by compilation or Windows runtime tests. Restore conflicts are refused rather than resolved with rename/replace. Thumbnail cache beyond the active preview, Windows context menu registration, executable icon resources and complete localization remain pending. Test with disposable files in a Windows VM.

Manual build: cargo build --release; cargo test. No automated builds configured or run.
