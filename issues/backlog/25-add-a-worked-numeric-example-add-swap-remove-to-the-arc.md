---
id: b1-25
title: "Add a worked numeric example (add, swap, remove) to the architecture docs"
labels: docs, good first issue
wave: 2
difficulty: easy
effort: 2 h
---

## Context
`ARCHITECTURE.md` explains the invariants, but a newcomer cannot see the numbers. A concrete walk-through helps contributors and reviewers check the rounding rules.

## Work
Pick small round numbers and show: first deposit (including the locked `MINIMUM_LIQUIDITY`), a second deposit that is ratio-matched, a swap with the 30 bps fee (show the formula in `quote_swap_output` applied step by step), and a partial withdrawal. Verify every number by running it in a test or the `make demo` flow and say so.

## Acceptance criteria
- Each number is reproducible; include the command or test name used to verify.
- States which way each step rounds and why.
