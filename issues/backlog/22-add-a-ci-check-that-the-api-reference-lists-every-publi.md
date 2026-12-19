---
id: b1-22
title: "Add a CI check that the API reference lists every public entrypoint"
labels: ci, docs
wave: 2
difficulty: medium
effort: 3-4 h
---

## Context
`docs/API_REFERENCE.md` is maintained by hand. A new `pub fn` in the `#[contractimpl]` block of `contracts/amm_pool/src/lib.rs` can be added without the reference being updated.

## Work
Write a small script (bash or Python, committed under `scripts/`) that extracts the public entrypoint names from `lib.rs` and fails if any is missing from `docs/API_REFERENCE.md`. Run it in CI. Fix any entrypoint the check finds undocumented.

## Acceptance criteria
- The script prints the missing names and exits non-zero when one is missing.
- CI runs it and it passes after the docs are fixed.
