---
id: b1-06
title: "Test pause / unpause idempotency and event emission"
labels: tests, good first issue
wave: 1
difficulty: easy
effort: 1-2 h
existing: 75
---

## Context
`set_paused` in `lib.rs` writes the flag and emits a `PauseEvent` every time it is called. Calling `pause` twice, or `unpause` when not paused, is not covered by a test and the intended behaviour is not documented.

## Work
Add tests for: pause when already paused, unpause when not paused, the `PauseEvent` payload each time, and `get_paused` before and after. Document the observed behaviour (idempotent, event emitted each call) in `docs/API_REFERENCE.md`.

## Acceptance criteria
- Tests assert state and the emitted event for each call.
- The API reference states the behaviour.
- If you believe repeated events are undesirable, open a separate issue; do not change behaviour here.
