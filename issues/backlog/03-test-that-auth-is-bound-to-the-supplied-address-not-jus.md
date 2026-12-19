---
id: b1-03
title: "Test that auth is bound to the supplied address, not just \"some signer\""
labels: tests, security
wave: 1
difficulty: medium
effort: 3-4 h
existing: 72
---

## Context
Entrypoints call `admin.require_auth()` / `provider.require_auth()` and then compare the address with stored state. Most existing tests use `env.mock_all_auths()`, which authorizes every address, so they cannot show that a different signer is rejected. See `test_*_requires_*_auth` in `contracts/amm_pool/src/test.rs`.

## Work
Using `env.mock_auths(...)` for a specific address, add tests that:
- `set_fee_rate`, `propose_admin`, `pause`, `unpause` fail when authorization is supplied for an address other than the stored admin, even if that other address is passed as the `admin` argument.
- `accept_admin` fails when a non-pending address signs.
- `add_liquidity`, `remove_liquidity` and `swap_exact_tokens_for_tokens` cannot be authorized by anyone except the provider/trader argument.

## Acceptance criteria
- Each test asserts the exact auth failure or typed error.
- Tests do not use `mock_all_auths()` for the negative case.
- No production code changes.
