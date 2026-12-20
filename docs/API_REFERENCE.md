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
add_liquidity(provider, amount_a, amount_b, amount_a_min, amount_b_min, deadline) -> Result<i128, ContractError>
```

Deposits tokens into the pool and mints LP shares to `provider` (requires `provider` auth). On the first deposit, both `amount_a` and `amount_b` are transferred and `MINIMUM_LIQUIDITY` (`1_000`) shares are permanently locked in `lp_token_supply`. On subsequent deposits, the contract computes ratio-matched amounts up to `(amount_a, amount_b)` and transfers only the matched amounts. Rejects when paused, past `deadline`, or below `amount_a_min` / `amount_b_min`.

### `remove_liquidity`

```text
remove_liquidity(provider, lp_token_amount, amount_a_min, amount_b_min, deadline) -> Result<(i128, i128), ContractError>
```

Burns `lp_token_amount` LP shares from `provider` (requires `provider` auth) and returns `(amount_a, amount_b)` pro-rata from pool reserves, rounding down. Remains available while the pool is paused. Prunes the provider's persistent storage entry when their remaining LP balance reaches zero.

### `swap_exact_tokens_for_tokens`

```text
swap_exact_tokens_for_tokens(trader, token_in, amount_in, amount_out_min, deadline) -> Result<i128, ContractError>
```

Swaps an exact `amount_in` of `token_in` (either `token_a` or `token_b`) for at least `amount_out_min` of the paired token (requires `trader` auth). Applies the configured basis-point fee (`0..=1_000`, default `30` bps) and retains fees in pool reserves for liquidity providers. Rejects when paused, past `deadline`, or when output is below `amount_out_min`.

### `get_swap_quote`

```text
get_swap_quote(token_in, amount_in) -> Result<i128, ContractError>
```

Read-only entrypoint that returns the exact output amount `swap_exact_tokens_for_tokens` would produce for `amount_in` of `token_in` given current pool reserves and fee rate. Requires no authorization, writes no storage, and does not extend storage TTLs. Returns the same validation and math errors as a swap (`InvalidAmount`, `NotInitialized`, `InvalidToken`, `InvalidReserve`, `InvalidFeeRate`, `InvalidOutput`, `ArithmeticOverflow`).

### `get_pool_info`

```text
get_pool_info() -> Result<PoolInfo, ContractError>
```

Read-only entrypoint returning the current `PoolInfo` (`token_a`, `token_b`, `reserve_a`, `reserve_b`, `total_liquidity`, `lp_token_supply`), or `NotInitialized` if the pool has not been initialized.

### `get_liquidity_position`

```text
get_liquidity_position(provider) -> LiquidityPosition
```

Read-only entrypoint returning `provider`'s current `LiquidityPosition` (`amount`, `lp_token_balance`), or zeroes if no position exists.

