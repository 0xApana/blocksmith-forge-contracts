---
id: b1-17
title: "Add a read-only swap quote entrypoint"
labels: enhancement, help wanted
wave: 2
difficulty: medium
effort: 4-6 h
---

## Context
Frontends need the expected output of a swap before submitting it. Today the only way is to simulate `swap_exact_tokens_for_tokens`, which requires auth and token balances. `math.rs` already exposes `quote_swap_output`, but there is no read-only entrypoint using it.

## Work
Add `get_swap_quote(env, token_in, amount_in) -> Result<i128, ContractError>` (name open to discussion in the PR) that reads pool state and the fee rate, returns the exact output a swap would produce, and writes nothing. Return the same errors the swap would (`InvalidToken`, `InvalidAmount`, etc.). Document it in `docs/API_REFERENCE.md` and add tests that the quote equals the real swap output.

## Acceptance criteria
- Quote equals the actual swap output in tests for both directions and several fee rates.
- The entrypoint does not modify state or extend TTL.
- The README Features list and API reference are updated; mention the public-interface addition in `CHANGELOG.md`.
