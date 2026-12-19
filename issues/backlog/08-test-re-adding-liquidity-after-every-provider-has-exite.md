---
id: b1-08
title: "Test re-adding liquidity after every provider has exited"
labels: tests, security
wave: 1
difficulty: medium
effort: 3 h
existing: 77
---

## Context
After all providers withdraw, only the locked `MINIMUM_LIQUIDITY` shares remain, so reserves are small but non-zero and `lp_token_supply` is `1_000`. A new deposit then goes through the "subsequent deposit" branch of `quote_deposit` with tiny reserves. This path is a classic source of rounding and ratio bugs and has no dedicated test.

## Work
Write a scenario test: add liquidity, swap a few times, withdraw all LP shares from every provider, then add liquidity again. Assert: no panic or division by zero, the matched amounts round in the pool's favour, token balances held by the pool equal `reserve_a` / `reserve_b`, and `remove_liquidity` afterwards returns no more than was deposited.

## Acceptance criteria
- The scenario test passes and asserts conservation of tokens.
- If it reveals a real bug, document it with a failing test and open a separate issue; do not fix it here.
