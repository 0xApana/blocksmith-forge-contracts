# Contract API Reference

Crate: `amm_pool` (`contracts/amm_pool`)  
SDK: `soroban-sdk = "=21.7.7"`

## Amount Units & Decimal Convention

All `i128` amount arguments and return values across `amm_pool` represent **raw token units** (each token's smallest indivisible base unit, transferred directly via Soroban `TokenClient`). The contract does **not** read, store, verify, or normalize token decimals, nor does it perform oracle pricing. Callers must scale human-readable values by each token's decimal convention off-chain before calling entrypoints and when formatting returned amounts.

For example, if a token uses `7` decimals ($1 \text{ token} = 10^7 \text{ raw units}$), `100.5` tokens is represented off-chain as `1_005_000_000` raw units (`100.5 * 10^7`). If a paired token uses `6` decimals ($1 \text{ token} = 10^6 \text{ raw units}$), `100.5` tokens is represented off-chain as `100_500_000` raw units (`100.5 * 10^6`).

## Entrypoints

All mutation methods require authorization from the supplied actor/admin address. Deadlines are inclusive: a call is valid when the current ledger sequence is equal to the supplied deadline and expires when the current sequence is greater.

### Initialization and administration

- `initialize(token_a, token_b, admin)` — initialize the distinct token pair; sets the fee to 30 bps. Requires `admin` auth and can be called once.
- `set_fee_rate(admin, fee_rate)` — update fee from 0 through 1,000 bps; requires current admin auth.
- `propose_admin(admin, new_admin)` — store a pending admin; current admin auth required.
- `accept_admin(new_admin)` — accept the pending transfer; pending address auth required. The prior admin cannot accept it on the new address's behalf.
- `pause(admin)` / `unpause(admin)` — admin-only. Pausing rejects swaps and deposits but does not prevent withdrawals.
- `get_admin()`, `get_pending_admin()`, `get_fee_rate()`, and `get_paused()` — query administrative state. `get_admin` returns `AdminNotSet` and `get_pending_admin` returns `PendingAdminNotSet` when the corresponding address is not stored.

### `add_liquidity`

```text
add_liquidity(provider, amount_a, amount_b, amount_a_min, amount_b_min, deadline)
```

## Validation Order (Error Precedence)

When a call violates more than one check at once, the order below decides which
`ContractError` is returned — earlier checks win. This is pinned here because a
refactor that reorders checks changes which error integrators see for the same bad
call, even though the call is rejected either way.

### `add_liquidity`

1. `provider.require_auth()`
2. `validate_positive_amount(amount_a)` → `InvalidAmount`
3. `validate_positive_amount(amount_b)` → `InvalidAmount`
4. `validate_minimum_amount(amount_a_min)` → `InvalidAmount` (negative minimum)
5. `validate_minimum_amount(amount_b_min)` → `InvalidAmount` (negative minimum)
6. `check_deadline` → `DeadlineExpired`
7. pause check → `Paused`
8. `enter_non_reentrant` → `Reentrancy`
9. `read_pool_info` → `NotInitialized`
10. `quote_deposit` → `InvalidReserve` / `InvalidPoolRatio` / `InsufficientLiquidity` / `ArithmeticOverflow`
11. slippage check (`used_a < amount_a_min || used_b < amount_b_min`) → `SlippageExceeded`

So an expired deadline on an uninitialized pool returns `DeadlineExpired`, not
`NotInitialized`: the deadline check (step 6) runs before the pool-info read (step 9).

### `remove_liquidity`

1. `provider.require_auth()`
2. `validate_positive_amount(lp_token_amount)` → `InvalidAmount`
3. `validate_minimum_amount(amount_a_min)` → `InvalidAmount`
4. `validate_minimum_amount(amount_b_min)` → `InvalidAmount`
5. `check_deadline` → `DeadlineExpired`
6. `enter_non_reentrant` → `Reentrancy` (no pause check — withdrawals stay available while paused)
7. `read_pool_info` → `NotInitialized`
8. `read_position` → `NoLiquidityPosition`
9. LP balance check → `InsufficientLpBalance`
10. `quote_withdrawal` → `InvalidReserve` / `AmountOutTooSmall`
11. slippage check → `SlippageExceeded`

### `swap_exact_tokens_for_tokens`

1. `trader.require_auth()`
2. `validate_positive_amount(amount_in)` → `InvalidAmount`
3. `amount_out_min < 0` → `InvalidAmount`
4. `check_deadline` → `DeadlineExpired`
5. pause check → `Paused`
6. `enter_non_reentrant` → `Reentrancy`
7. `read_pool_info` → `NotInitialized`
8. `token_in` match → `InvalidToken`
9. `quote_swap_output` → `InvalidReserve` / `InvalidAmount` / `InvalidOutput` / `ArithmeticOverflow`
10. slippage check (`amount_out < amount_out_min`) → `SlippageExceeded`

So a wrong `token_in` on a pool with bad slippage bounds returns `InvalidToken`
(step 8), before the output is ever quoted (step 9).

### `set_fee_rate`, `propose_admin`, `pause`/`unpause` (via `set_paused`)

1. `admin.require_auth()`
2. `has_pool_info` → `NotInitialized`
3. `require_admin` → `AdminNotSet` (no admin stored) / `NotAuthorized` (mismatch)
4. `set_fee_rate` only: `fee_rate > MAX_FEE_BPS` → `InvalidFeeRate`

So a paused-pool call with the wrong admin returns `NotAuthorized`, since admin
validation (step 3) runs before any fee-rate or pause-state check.

### `accept_admin`

1. `new_admin.require_auth()`
2. `has_pool_info` → `NotInitialized`
3. `read_pending_admin` → `PendingAdminNotSet`
4. `pending_admin != new_admin` → `NotAuthorized`

