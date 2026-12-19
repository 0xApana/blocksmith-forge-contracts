---
id: b1-26
title: "Clarify the meaning of PoolInfo.total_liquidity versus lp_token_supply"
labels: docs, help wanted
wave: 2
difficulty: medium
effort: 2-3 h
existing: 25
---

## Context
`PoolInfo` in `types.rs` has both `total_liquidity` and `lp_token_supply`. In `lib.rs`, `total_liquidity` is increased by a deposit sum in `add_liquidity` and reduced by a computed "burned pool basis" in `remove_liquidity`, which is different from share supply. The purpose of the field, and whether integrators should rely on it, is not documented.

## Work
Read the code paths and document in rustdoc (`types.rs`), `ARCHITECTURE.md` and the API reference what `total_liquidity` represents, its units, and whether it is exact or rounded. Add a test asserting its value after a deposit, a swap and a withdrawal. If it turns out to be redundant or misleading, record that finding in the PR; do not remove it in this issue.

## Acceptance criteria
- A clear definition in code docs and the API reference.
- A test asserting the value through the scenario above.
