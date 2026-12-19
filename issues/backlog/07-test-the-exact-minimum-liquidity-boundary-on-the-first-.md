---
id: b1-07
title: "Test the exact MINIMUM_LIQUIDITY boundary on the first deposit"
labels: tests, good first issue
wave: 1
difficulty: easy
effort: 1-2 h
existing: 76
---

## Context
`quote_deposit` in `math.rs` rejects a first deposit when `floor(sqrt(amount_a * amount_b)) <= MINIMUM_LIQUIDITY` (`1_000`). The boundary is easy to get wrong in a refactor and is not tested exactly.

## Work
Add tests for first deposits whose geometric mean is exactly `1_000` (rejected with `InsufficientLiquidity`), exactly `1_001` (accepted, minting `1` LP share to the provider and locking `1_000`), and one below. Also assert `lp_token_supply` and the provider position after the successful case.

## Acceptance criteria
- Tests cover `999`, `1_000`, `1_001`.
- Comments explain why the equality case is rejected.
