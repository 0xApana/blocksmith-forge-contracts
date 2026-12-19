---
id: b1-01
title: "Add a test for every ContractError variant, or mark it unreachable"
labels: tests, good first issue
wave: 1
difficulty: medium
effort: 3-5 h
existing: 70
---

## Context
`contracts/amm_pool/src/errors.rs` defines 22 variants (`1..=22`). Several (for example `DivisionByZero`, `InvalidOutput`, `ArithmeticOverflow`) may only be reachable through internal paths, and it is not recorded which variants are covered by a test and which cannot be triggered through the public entrypoints.

## Work
1. List each variant and find the test(s) in `contracts/amm_pool/src/test.rs` and `contracts/amm_pool/tests/integration.rs` that trigger it through a public entrypoint.
2. For each uncovered variant, add a test that triggers it and asserts the exact typed error.
3. For variants that cannot be reached through public entrypoints, add a short comment above the variant stating why, and cover the underlying helper in `math.rs` with a unit test where possible.
4. Add a short table (variant, entrypoint that returns it, test name) to the test module docs or `SECURITY.md`.

## Acceptance criteria
- Every variant is either covered by a test asserting the exact error or documented as internally unreachable.
- `cargo test --workspace --locked` passes.
- No change to contract behaviour or error codes.

## Out of scope
Adding or renumbering errors.
