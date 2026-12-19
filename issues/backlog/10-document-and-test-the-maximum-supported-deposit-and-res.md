---
id: b1-10
title: "Document and test the maximum supported deposit and reserve sizes"
labels: docs, tests, help wanted
wave: 1
difficulty: medium
effort: 3 h
hold: "Overlaps #26 (quote tests near i128 limits). Keep only the documentation of supported sizes, then remove this line."
---

## Context
The first deposit computes `checked_mul(amount_a, amount_b)` in `i128` (`math.rs`, `quote_deposit`). Products above roughly `1.7e38` return `ArithmeticOverflow`, so there is a practical cap on first-deposit sizes. Swap and withdrawal paths multiply by reserves and supply in the same way. The supported range is not documented, and the behaviour near the limit is not tested.

## Work
1. Determine the largest `amount_a`/`amount_b` accepted on first deposit, and the largest swap input for a given reserve, with a short derivation.
2. Add tests just below and just above the limits asserting success and `ArithmeticOverflow` respectively.
3. Document the limits in `docs/API_REFERENCE.md` and the README "Known limitations", with the assumption on token decimals (7 on Stellar assets).

## Acceptance criteria
- Limits are documented with their derivation.
- Boundary tests exist for first deposit and swap.
- A wider-multiplication (mul-div) redesign is explicitly out of scope; open a separate issue if you want to propose it.
