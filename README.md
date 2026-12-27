# RustRecycle

A lightweight, open-source Windows Recycle Bin alternative written in Rust.

## 0.1.0 — Native File Enumeration & Restoration Integration

Development snapshot. Uses Windows Shell COM to enumerate the actual Recycle Bin, read item properties and request restore/delete through Shell context verbs. Includes selection, search, type filtering, sorting, confirmation, virtualized rows and Russian/English interface labels. Operations run on a background thread. No direct writes to the internal recycle storage.

Windows compilation and runtime are **not verified**. Shell verbs, property APIs, identity stability, cancellation and partial failures need validation on Windows. Date display is localized by Windows; date sorting and complete error localization are pending. Test destructive operations only in a disposable VM with test files.

## Manual build

Windows 10/11 x64, stable Rust, MSVC build tools.

    cargo build --release
    cargo test

No automatic build workflow is configured.

MIT license.
