---
id: b1-02
title: "Add a test that pins the numeric ContractError codes"
labels: tests, good first issue
wave: 1
difficulty: easy
effort: 1 h
existing: 71
---

## Context
Integrators decode errors by number. `ContractError` is `#[repr(u32)]` with values `1..=22` in `errors.rs`. Nothing fails if a variant is reordered or renumbered by accident, which would silently break clients.

## Work
Add a unit test asserting `ContractError::X as u32 == N` for every variant, with a comment that these values are part of the public interface. Reference `docs/API_REFERENCE.md` (Errors section) and confirm its table matches.

## Acceptance criteria
- The test fails if any variant's numeric value changes.
- `docs/API_REFERENCE.md` error table is consistent with the code (fix the doc if it is not).

## Out of scope
Changing any error code.
