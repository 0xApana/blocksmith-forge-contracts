---
id: b1-23
title: "Document the event schema for indexers"
labels: docs, help wanted
wave: 2
difficulty: medium
effort: 3 h
existing: 38
---

## Context
`events.rs` emits initialization, fee, admin, pause, liquidity and swap events, with payload structs in `types.rs`. `docs/API_REFERENCE.md` only mentions that events exist. Anyone building an indexer or UI has to read the source for topics and fields.

## Work
Add an "Events" section listing, for each event: the topic symbols, payload struct and fields with types, the entrypoint(s) that emit it, and an example decoded value taken from a test. Verify each entry against `events.rs` and the tests.

## Acceptance criteria
- Every emitted event is documented and matches the code.
- Examples come from real test output, not invented values.
