---
id: b1-24
title: "Document the storage layout and TTL parameters"
labels: docs, good first issue
wave: 2
difficulty: easy
effort: 2 h
---

## Context
`storage.rs` defines `INSTANCE_TTL_THRESHOLD`, `INSTANCE_TTL_EXTEND_TO`, `PERSISTENT_TTL_THRESHOLD` and `PERSISTENT_TTL_EXTEND_TO`, and `types.rs` defines `PoolDataKey`. The README and ARCHITECTURE mention TTL extension, but there is no single reference of what is stored where and for how long.

## Work
Add a table to `ARCHITECTURE.md`: each `PoolDataKey` variant, storage type (instance, persistent or temporary), what it holds, when it is written, and which TTL constants apply, with the approximate duration in days at 5 seconds per ledger (show the arithmetic). Include the reentrancy lock.

## Acceptance criteria
- Every key is listed and matches the code.
- TTL durations are calculated from the constants, with the formula shown.
