# Runtime validation — 0.1.0

Run on Windows 10 and 11 using disposable test files only. Do not empty a real user's bin during testing.

- Verify external delete/restore notifications, bursts, and changes during refresh or confirmation.
- Verify F5 and timer fallback when notification registration fails.
- Close and reopen application repeatedly; inspect process/thread/handle counts.
- Test 0, 100, 1000 and 10000 disposable entries in an isolated VM.
- Measure cold/warm startup, working set, private bytes, idle CPU over 60 seconds, and executable size.
- Verify restore collision protection and permanent deletion of selected disposable files; empty only an isolated test bin.
- Verify installer, portable ZIP, Russian/English and both themes.

Release gate: successful manual Windows build and recorded runtime results. No results claimed yet.
