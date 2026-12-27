# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Native Shell Notifications & Final Optimization

Uses a dedicated message-only window to receive Shell change notifications and trigger refreshes. Periodic auto-refresh is disabled by default; users can explicitly enable the fallback in settings. Notification registration is best-effort; if registration fails, manual refresh remains available.

No build or runtime validation has been run for this snapshot. Verify notification coverage, shutdown behavior, Windows 10/11 compatibility, and resource usage before release. GitHub Actions is manual-dispatch only.
