---
id: b1-09
title: "Test swaps at the boundary fee rates (0 and 1,000 bps) and tiny inputs"
labels: tests, good first issue
wave: 1
difficulty: easy
effort: 2 h
existing: 78
---

## Context
`set_fee_rate` allows `0..=MAX_FEE_BPS` (`1_000`, 10%). Existing swap tests focus on the default 30 bps. Behaviour at the extremes, and for inputs so small that the fee consumes them, is not asserted.

## Work
Add tests that, for fee rates `0` and `1_000`, perform a swap and assert the exact output and that `reserve_a * reserve_b` never decreases. Add a test with an input small enough that the effective input or output is zero and assert the exact typed error (`InsufficientLiquidity` or `InvalidOutput`, whichever applies).

## Acceptance criteria
- Exact outputs are asserted, with the hand calculation in a comment.
- The k-invariant is checked after each swap.
