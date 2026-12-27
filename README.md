# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Final UI & UX Overhaul

Development snapshot: revised toolbar, light/dark palette, resizable virtualized table, adjustable preview panel, empty states, known-size summary, file icon preference and settings reset. Native Shell integration and reversible desktop menu scripts are included. Conflict handling still blocks detected conflicts rather than offering native rename/replace. System Recycle Bin replacement is not implemented. OS-generated metadata and error strings follow Windows localization.

## Manual Windows x64 build

    cargo build --release --target x86_64-pc-windows-msvc
    cargo test --target x86_64-pc-windows-msvc

Requires stable Rust, MSVC and Windows SDK. After building, use scripts/PackagePortable.ps1 or installer/RustRecycle.iss. No build or runtime test has been performed; verify UI and native operations with disposable files in a Windows VM. No performance measurements are available.
