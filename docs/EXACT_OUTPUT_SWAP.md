# Design: Exact-Output Swap Entrypoint

Status: **draft, not implemented**. This document specifies `swap_tokens_for_exact_tokens`
so it can be reviewed and approved before any contract code is written. It does not
change `quote_swap_output` or any existing entrypoint.

## Signature

```text
swap_tokens_for_exact_tokens(
    env: Env,
    trader: Address,
    token_out: Address,
    amount_out: i128,
    amount_in_max: i128,
    deadline: u32,
) -> Result<i128, ContractError>
```

- `token_out` identifies the desired output token (`token_a` or `token_b`); the input
  token is the other side of the pair, mirroring how `swap_exact_tokens_for_tokens`
  takes `token_in` and infers the output token.
- Returns the exact `amount_in` actually transferred from `trader`.
- Mirrors `swap_exact_tokens_for_tokens`'s shape so both entrypoints are easy to reason
  about side by side; see the comparison table below.

| | exact-input (existing) | exact-output (this design) |
| --- | --- | --- |
| Fixed by caller | `amount_in` | `amount_out` |
| Caller's bound | `amount_out_min` (floor) | `amount_in_max` (ceiling) |
| Returns | `amount_out` | `amount_in` |
| Rounding | output rounds down | input rounds up |

## Required-input formula

Reusing `quote_swap_output`'s notation (`BPS_DENOMINATOR = 10_000`, `fee_rate` in bps,
`fee_multiplier = BPS_DENOMINATOR - fee_rate`):

```text
amount_out = floor(output_reserve * amount_in * fee_multiplier
                    / (input_reserve * BPS_DENOMINATOR + amount_in * fee_multiplier))
```

Solving for `amount_in` given a desired `amount_out` and rounding the result up (so the
pool never receives less than the exact-input formula would require to produce
`amount_out`):

```text
amount_in = ceil(input_reserve * amount_out * BPS_DENOMINATOR
                  / (fee_multiplier * (output_reserve - amount_out)))
```

Derivation: the exact-input formula rearranges to
`amount_in * fee_multiplier * (output_reserve - amount_out) = input_reserve * amount_out * BPS_DENOMINATOR`,
then `amount_in = numerator / (fee_multiplier * (output_reserve - amount_out))`, rounded
up (`div_ceil`, already used by `compute_optimal_amounts` in `math.rs`) because the
contract must never collect less input than the constant-product curve requires.

### Proof: `reserve_a * reserve_b` never decreases

Let `k_before = input_reserve * output_reserve` prior to the swap. After transferring
`amount_in` in and `amount_out` out:

```text
k_after = (input_reserve + amount_in) * (output_reserve - amount_out)
```

Substitute the *unrounded* required input
`amount_in_exact = input_reserve * amount_out * BPS_DENOMINATOR
                   / (fee_multiplier * (output_reserve - amount_out))`:

```text
k_after_exact = (input_reserve + amount_in_exact) * (output_reserve - amount_out)
              = input_reserve * (output_reserve - amount_out)
                + input_reserve * amount_out * BPS_DENOMINATOR / fee_multiplier
              = input_reserve * output_reserve
                + input_reserve * amount_out * (BPS_DENOMINATOR - fee_multiplier) / fee_multiplier
              = k_before + input_reserve * amount_out * fee_rate / fee_multiplier
```

Since `fee_rate >= 0`, `k_after_exact >= k_before`. Rounding `amount_in` up
(`amount_in >= amount_in_exact`) only increases the actual input transferred, and
`k_after` is monotonically increasing in `amount_in` for fixed `amount_out`, so
`k_after >= k_after_exact >= k_before`. The invariant holds with equality only when
`fee_rate == 0` and `amount_in` is not rounded up (i.e. the division was exact).

This is the exact-output mirror of the comment already on `quote_swap_output`, which
notes the exact-input interface rounds output down so `k_after >= k_before`.

## Edge cases

- **`amount_out >= output_reserve`**: the denominator `output_reserve - amount_out` is
  `<= 0`. Reject with `ContractError::InvalidReserve` before computing `amount_in`
  (the pool can never pay out its entire reserve or more).
- **`amount_out == 0`** (or negative): reject with `ContractError::InvalidAmount`,
  matching `validate_positive_amount`'s existing behavior for `add_liquidity` and
  `swap_exact_tokens_for_tokens`.
- **Overflow in intermediate products**: `input_reserve * amount_out` and
  `fee_multiplier * (output_reserve - amount_out)` must use `checked_mul`/`checked_sub`
  exactly like the rest of `math.rs`, surfacing `ContractError::ArithmeticOverflow`
  instead of panicking or wrapping.
- **`amount_in_max` slippage**: after computing `amount_in`, if `amount_in >
  amount_in_max`, reject with `ContractError::SlippageExceeded` — the same error
  `swap_exact_tokens_for_tokens` uses for its `amount_out_min` bound, kept symmetric
  rather than introducing a new variant.
- **`fee_rate == MAX_FEE_BPS` (100%, i.e. `fee_multiplier == 0`)**: the denominator is
  zero; `checked_div` already returns `ContractError::DivisionByZero` for this, so no
  extra guard is needed beyond the shared arithmetic helpers. (Today `MAX_FEE_BPS` caps
  at `1_000` bps / 10%, so `fee_multiplier` can never reach zero in practice, but the
  formula should not rely on that external constraint.)
- **Invalid `token_out`**: reject with `ContractError::InvalidToken`, matching
  `swap_exact_tokens_for_tokens`'s handling of an unrecognized `token_in`.
- **Pause / deadline / reentrancy**: follow the same check order as
  `swap_exact_tokens_for_tokens` (auth, amount validation, deadline, pause check,
  reentrancy guard, then pool-state reads) — see `docs/API_REFERENCE.md`'s validation
  order section.

## Test list (for the implementing PR)

1. **Happy path**: compute `amount_in` for a mid-size `amount_out`, execute the swap,
   assert the exact `amount_in` was transferred and reserves update to
   `(input_reserve + amount_in, output_reserve - amount_out)`.
2. **Round-trip property**: for a range of `(reserves, amount_out)` inputs, compute
   `amount_in` via the new quote function, then feed that `amount_in` into
   `quote_swap_output` and assert the resulting output is `>= amount_out` (the
   round-up on input must never shortchange the trader).
3. **`amount_out >= output_reserve`** → `InvalidReserve`.
4. **`amount_out == 0`** and **`amount_out < 0`** → `InvalidAmount`.
5. **`amount_in_max` slippage**: construct reserves where the required `amount_in`
   exceeds a supplied `amount_in_max` → `SlippageExceeded`.
6. **Overflow**: reserves/`amount_out` large enough that `input_reserve * amount_out`
   or `fee_multiplier * (output_reserve - amount_out)` overflow `i128` →
   `ArithmeticOverflow`.
7. **Invariant property**: after a successful swap, `reserve_a * reserve_b` (as `u128`)
   is `>=` its value before the swap, across many randomized reserves/amounts (mirrors
   the existing `k` invariant check in `tests/integration.rs`).
8. **Invalid `token_out`** → `InvalidToken`.
9. **Fee-rate boundary**: `fee_rate == 0` and `fee_rate == MAX_FEE_BPS` both produce a
   finite, correctly rounded `amount_in`.
10. **Exact divisibility**: an `(reserves, amount_out)` pair where the required input
    divides evenly — `amount_in` must equal the exact quotient, not quotient + 1 (the
    round-up must not over-round an already-exact result).

## Out of scope for this issue

- No contract code changes. This document is the full deliverable; a follow-up issue
  implements `swap_tokens_for_exact_tokens` in `math.rs` / `lib.rs` plus the tests
  listed above.
- Does not revisit `MAX_FEE_BPS` or any other existing constant.
