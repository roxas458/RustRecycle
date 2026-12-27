# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Native Desktop Integration & Final Core Polish

Adds chronological deletion-date sorting, bounded thumbnail cache (32 entries), Windows executable icon resource generation and optional desktop shortcut script. Restore preflight refuses detected conflicts; full rename/replace dialog remains pending. Windows context menu registration and replacement of the actual system Recycle Bin desktop icon are not implemented. Localization remains partial.

## Manual Windows x64 build

Install stable Rust and Visual Studio C++ build tools with Windows SDK. Run:

    cargo build --release --target x86_64-pc-windows-msvc

Or use the default x64 MSVC target with cargo build --release. The shortcut script expects the default target output at target/release/rustrecycle.exe. Run scripts/DesktopShortcut.ps1 after building, or use -Remove to remove the shortcut. No system registry changes are made.

No automated builds or tests were run. Windows compilation, icon resource generation, native Shell behavior and performance remain unverified. Test with disposable files in a VM before destructive operations.
