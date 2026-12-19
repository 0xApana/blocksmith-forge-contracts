---
id: b1-11
title: "Run the invariant fuzz test over multiple seeds"
labels: tests, help wanted
wave: 1
difficulty: medium
effort: 3 h
---

## Context
`test_property_fuzz_invariants_across_random_operations` in `contracts/amm_pool/tests/integration.rs` uses one fixed seed (`0x5EED_CAFE_BABE_1234`), so it explores a single operation sequence. That is deterministic (good) but narrow.

## Work
Refactor the test body into a function taking a seed, run it over a fixed list of several seeds by default, and allow an optional environment variable to supply an extra seed or iteration count. Print the seed on failure so a failure can be reproduced.

## Acceptance criteria
- Default `cargo test` runs a fixed set of seeds in under 30 seconds on CI.
- A failing seed is printed and reproducible via the environment variable.
- The invariants asserted by the current test are unchanged.
