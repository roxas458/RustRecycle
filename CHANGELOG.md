# Changelog

## Unreleased

- Correct the native SHQUERYRBINFO field order (size in bytes before item count) and its ABI regression test. Pending a new Windows build.

## 0.1.1 — 2026-12-27

- Scope Shell notifications to the Recycle Bin and use new-delivery notifications.
- Improve notification worker shutdown and native resource cleanup.
- Recheck restore destinations immediately before each operation.
- Release preview bitmap and device context resources through RAII.
- Stop Shell enumeration when requested items are found.
- Reduce repeated name normalization during sorting and bound icon caching.
- Improve error and preview state handling; add large-size formatting tests.

- Keep periodic refresh active after restore conflicts.
- Extend size formatting to EiB and add boundary tests.
- Refreshed Windows packages from build #7; automated tests passed and the owner reported successful manual testing.

## 0.1.0

- Initial public release for Windows 10/11 x64.
