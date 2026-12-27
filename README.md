# RustRecycle

A lightweight, open-source Windows Recycle Bin alternative written in Rust.

## 0.1.0 — Native Recycle Bin & Core Foundation

Early development. The initial GUI queries real Windows Recycle Bin statistics, supports refresh, light/dark themes and confirmed emptying via Shell API. Browsing and restoring individual items currently opens Windows Explorer. Native item enumeration and restoration are planned, not implemented.

## Build

Windows 10/11 x64, stable Rust (edition 2024), MSVC build tools.

    cargo build --release
    cargo test

Windows compilation and runtime behavior have not yet been verified. Test destructive operations only in a disposable Windows VM with test files.

## Architecture

- model: statistics and formatting
- shell: native Windows Shell calls
- ui: egui desktop interface and background operations

MIT license.
