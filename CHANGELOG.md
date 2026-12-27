# Changelog

## 0.1.1 — pending Windows validation

- Scope Shell notifications to the Recycle Bin and use new-delivery notifications.
- Improve notification worker shutdown and native resource cleanup.
- Recheck restore destinations immediately before each operation.
- Release preview bitmap and device context resources through RAII.
- Stop Shell enumeration when requested items are found.
- Reduce repeated name normalization during sorting and bound icon caching.
- Improve error and preview state handling; add large-size formatting tests.

## 0.1.0

- Initial public release for Windows 10/11 x64.
