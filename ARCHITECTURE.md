# Architecture Overview

## 1. Crate & Module Structure

The workspace (`Cargo.toml`) contains one Soroban smart contract crate: `contracts/amm_pool`.

```text
contracts/amm_pool/
├── Cargo.toml
├── src/
│   ├── lib.rs        # Public AMMPool contract entrypoints & CEI orchestration
│   ├── errors.rs     # Typed ContractError enum (codes 1..=22)
│   ├── types.rs      # Storage keys, PoolInfo, LiquidityPosition, event structs
│   ├── math.rs       # Checked i128 arithmetic, sqrt, deposit/withdraw/swap quotes
│   ├── storage.rs    # Instance/persistent/temporary storage & TTL lifecycle helpers
│   ├── events.rs     # Soroban event publishing helpers
│   └── test.rs       # Unit, auth, event, TTL, and reentrancy tests
└── tests/
    ├── integration.rs # Full lifecycle integration & randomized invariant tests
    └── share_inflation.rs # Adversarial first-depositor share-inflation scenarios
```

## 2. State & Soroban Storage Layout

Storage keys are defined by `PoolDataKey` in `contracts/amm_pool/src/types.rs` and managed by `contracts/amm_pool/src/storage.rs`.

| Key (`PoolDataKey`) | Storage Type | What It Holds | When Written | TTL Constants & Lifecycle |
| --- | --- | --- | --- | --- |
| `PoolInfo` | `Instance` | `PoolInfo` (`token_a`, `token_b`, `reserve_a`, `reserve_b`, `total_liquidity`, `lp_token_supply`) | `initialize`, `add_liquidity`, `remove_liquidity`, `swap_exact_tokens_for_tokens` | `INSTANCE_TTL_THRESHOLD` (~10 days) / `INSTANCE_TTL_EXTEND_TO` (~225 days); extended via `extend_instance_ttl` on every state-mutating call |
| `LiquidityProvider(Address)` | `Persistent` | `LiquidityPosition` (`amount`, `lp_token_balance`) | `add_liquidity`, `remove_liquidity` (via `write_or_prune_position`) | `PERSISTENT_TTL_THRESHOLD` (~10 days) / `PERSISTENT_TTL_EXTEND_TO` (~225 days); extended on write via `extend_provider_ttl`, pruned when `lp_token_balance == 0` |
| `Admin` | `Instance` | `Address` (current pool administrator) | `initialize`, `accept_admin` | Shares instance TTL (`INSTANCE_TTL_THRESHOLD` / `INSTANCE_TTL_EXTEND_TO`) |
| `FeeRate` | `Instance` | `u32` (swap fee rate in basis points, `0..=1_000`, default `30`) | `initialize`, `set_fee_rate` | Shares instance TTL (`INSTANCE_TTL_THRESHOLD` / `INSTANCE_TTL_EXTEND_TO`) |
| `PendingAdmin` | `Instance` | `Address` (proposed successor administrator) | `propose_admin` (removed in `accept_admin`) | Shares instance TTL (`INSTANCE_TTL_THRESHOLD` / `INSTANCE_TTL_EXTEND_TO`) |
| `Paused` | `Instance` | `bool` (whether swaps and liquidity additions are paused; defaults to `false` if unset) | `pause`, `unpause` | Shares instance TTL (`INSTANCE_TTL_THRESHOLD` / `INSTANCE_TTL_EXTEND_TO`) |
| `ReentrancyLock` | `Temporary` | `bool` (`true` while a mutating external-call entrypoint is active) | Set on entry (`enter_non_reentrant`) and removed on exit (`exit_non_reentrant`) of `add_liquidity`, `remove_liquidity`, and `swap_exact_tokens_for_tokens` | None (ephemeral per-invocation guard; explicitly removed before the call returns) |

Separating `LiquidityProvider(Address)` into `Persistent` storage ensures the contract's `Instance` entry remains constant-sized regardless of how many liquidity providers participate. Read-only entrypoints (such as `get_pool_info`, `get_swap_quote`, `get_liquidity_position`, `get_admin`, `get_pending_admin`, `get_fee_rate`, and `get_paused`) do not write storage or extend TTLs.

### TTL Parameters (`src/storage.rs`)

Assuming Stellar's average ledger close time of **5 seconds per ledger** (`86_400` seconds/day = `17_280` ledgers/day), approximate durations are computed with:

```text
days = (ledgers * 5 seconds/ledger) / 86_400 seconds/day
```

| Constant | Value (ledgers) | Arithmetic (`ledgers * 5 / 86_400`) | Approximate Duration | Applies To |
| --- | ---: | --- | ---: | --- |
| `INSTANCE_TTL_THRESHOLD` | `172_800` | `172_800 * 5 / 86_400 = 864_000 / 86_400` | `10` days | Instance storage (`PoolInfo`, `Admin`, `FeeRate`, `PendingAdmin`, `Paused`) |
| `INSTANCE_TTL_EXTEND_TO` | `3_888_000` | `3_888_000 * 5 / 86_400 = 19_440_000 / 86_400` | `225` days | Instance storage (`PoolInfo`, `Admin`, `FeeRate`, `PendingAdmin`, `Paused`) |
| `PERSISTENT_TTL_THRESHOLD` | `172_800` | `172_800 * 5 / 86_400 = 864_000 / 86_400` | `10` days | Persistent storage (`LiquidityProvider(Address)`) |
| `PERSISTENT_TTL_EXTEND_TO` | `3_888_000` | `3_888_000 * 5 / 86_400 = 19_440_000 / 86_400` | `225` days | Persistent storage (`LiquidityProvider(Address)`) |

## 3. Core AMM Mathematics (`src/math.rs`)

### Initial Liquidity (`lp_token_supply == 0`)

- `liquidity = floor(sqrt(amount_a * amount_b))`
- Requires `liquidity > MINIMUM_LIQUIDITY` (`1_000`).
- `lp_tokens = liquidity - MINIMUM_LIQUIDITY` are credited to the initial provider.
- `lp_token_supply = liquidity` permanently locks `MINIMUM_LIQUIDITY` shares in the pool so reserves cannot be fully drained back to zero supply.
- Square root and initial LP supply round down, favoring the pool.

### Subsequent Liquidity (`lp_token_supply > 0`)

- Computes the required matched counterpart token with ceiling division, so the pool does not receive less than the reserve-proportional amount.
- Transfers the matched pair without exceeding either requested amount.
- Mints `lp_tokens = min(floor(used_a * lp_token_supply / reserve_a), floor(used_b * lp_token_supply / reserve_b))`.
- Minted LP shares round down, favoring the existing pool.

### Liquidity Removal

- `amount_a = floor(reserve_a * lp_token_amount / lp_token_supply)`
- `amount_b = floor(reserve_b * lp_token_amount / lp_token_supply)`
- Withdrawals round down, favoring the pool.
- Reduces `pool_info.total_liquidity` and `position.amount` proportionally to burned shares, guaranteeing no underflow when swaps alter reserve sums.

### Constant-Product Swaps

With `BPS_DENOMINATOR = 10_000` and `fee_rate <= 1_000`:

```text
amount_in_with_fee = amount_in * (10_000 - fee_rate)
amount_out = floor((output_reserve * amount_in_with_fee) / (input_reserve * 10_000 + amount_in_with_fee))
```

- Gross `amount_in` is added to the input reserve while `amount_out` is deducted from the output reserve, keeping fees inside the pool for LPs and preserving `reserve_a * reserve_b` monotonicity.
- Swap output rounds down; an exact-output API would need to round required inputs up.

### Worked Numeric Example (Add, Swap, Remove)

Every value below is verified by `test_architecture_worked_numeric_example` in `contracts/amm_pool/tests/integration.rs`:

```bash
cargo test -p amm_pool --test integration test_architecture_worked_numeric_example --locked
```

Assume a newly initialized pool with the default `30` bps (`0.30%`) swap fee (`BPS_DENOMINATOR = 10_000`, `MINIMUM_LIQUIDITY = 1_000`).

#### Step 1: First deposit (LP1)

LP1 calls `add_liquidity(lp1, amount_a = 10_000, amount_b = 40_000, 0, 0, u32::MAX)`:

1. `liquidity = floor(sqrt(10_000 * 40_000)) = floor(sqrt(400_000_000)) = 20_000`
2. `lp_tokens = 20_000 - MINIMUM_LIQUIDITY (1_000) = 19_000` credited to LP1
3. `lp_token_supply = 20_000` (`1_000` shares are permanently locked)

- **Rounding**: `integer_sqrt` rounds **down** (`floor`), favoring the pool so initial supply is never overestimated.
- **State after Step 1**: `reserve_a = 10_000`, `reserve_b = 40_000`, `lp_token_supply = 20_000`, `k = 400_000_000`.

#### Step 2: Second deposit, ratio-matched (LP2)

LP2 offers `amount_a = 5_000` and `amount_b = 25_000` (more token B than the current `1:4` reserve ratio requires):

1. `optimal_b = ceil(5_000 * 40_000 / 10_000) = 20_000`
2. Because `optimal_b (20_000) <= amount_b (25_000)`, the pool transfers `used_a = 5_000` and `used_b = 20_000` (the extra `5_000` of token B remains in LP2's wallet).
3. `ratio_a = floor(5_000 * 20_000 / 10_000) = 10_000`
4. `ratio_b = floor(20_000 * 20_000 / 40_000) = 10_000`
5. `lp_tokens = min(10_000, 10_000) = 10_000`

- **Rounding**: `compute_optimal_amounts` uses `div_ceil` (rounds **up**) for the counterpart token so a depositor cannot underpay due to integer truncation; LP share minting uses integer division (rounds **down**) and takes `min` so existing LPs are never diluted.
- **State after Step 2**: `reserve_a = 15_000`, `reserve_b = 60_000`, `lp_token_supply = 30_000` (LP1: `19_000`, LP2: `10_000`, locked: `1_000`), `k = 900_000_000`.

#### Step 3: Swap with 30 bps fee (Trader)

Trader swaps `amount_in = 1_000` of token A for token B via `swap_exact_tokens_for_tokens`. Applying `quote_swap_output(15_000, 60_000, 1_000, 30)` step by step:

1. `fee_multiplier = 10_000 - 30 = 9_970`
2. `amount_in_with_fee = 1_000 * 9_970 = 9_970_000`
3. `numerator = 60_000 * 9_970_000 = 598_200_000_000`
4. `scaled_reserve = 15_000 * 10_000 = 150_000_000`
5. `denominator = 150_000_000 + 9_970_000 = 159_970_000`
6. `amount_out = floor(598_200_000_000 / 159_970_000) = floor(3_739.451...) = 3_739`

- **Rounding**: integer division rounds **down** (`floor`), favoring the pool and ensuring the constant-product invariant `k` never decreases.
- **State after Step 3**: `reserve_a = 15_000 + 1_000 = 16_000` (gross input stays in the pool so fees accrue to LPs), `reserve_b = 60_000 - 3_739 = 56_261`, `lp_token_supply = 30_000`, `k = 900_176_000` (up from `900_000_000`).

#### Step 4: Partial withdrawal (LP2)

LP2 burns half of their shares (`lp_token_amount = 5_000` out of `10_000`) via `remove_liquidity`:

1. `amount_a = floor(16_000 * 5_000 / 30_000) = floor(2_666.666...) = 2_666`
2. `amount_b = floor(56_261 * 5_000 / 30_000) = floor(9_376.833...) = 9_376`

- **Rounding**: both withdrawal amounts round **down** (`floor`), favoring the pool so burning shares never extracts more than their exact pro-rata claim on reserves.
- **State after Step 4**: `reserve_a = 13_334`, `reserve_b = 46_885`, `lp_token_supply = 25_000` (LP1: `19_000`, LP2: `5_000`, locked: `1_000`).

| Step | Action | Token A Δ (pool) | Token B Δ (pool) | LP shares Δ | `reserve_a` | `reserve_b` | `lp_token_supply` |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | LP1 initial deposit | `+10_000` | `+40_000` | `+19_000` (+`1_000` locked) | `10_000` | `40_000` | `20_000` |
| 2 | LP2 ratio-matched deposit | `+5_000` | `+20_000` | `+10_000` | `15_000` | `60_000` | `30_000` |
| 3 | Trader swap A → B (30 bps) | `+1_000` | `-3_739` | `0` | `16_000` | `56_261` | `30_000` |
| 4 | LP2 partial withdrawal | `-2_666` | `-9_376` | `-5_000` | `13_334` | `46_885` | `25_000` |

## 4. Administration and upgradeability

The current administrator controls the capped fee, pause state, and proposal of a successor; the successor must authorize `accept_admin`. Pausing blocks only swaps and deposits, not withdrawals. The contract contains no in-contract Wasm-upgrade entrypoint or admin-controlled upgrade mechanism. Deployment-level upgrade authority is not established by this source and must be confirmed for a deployed instance (`TODO`). See the [Testnet verification procedure](docs/UPGRADE_VERIFICATION.md).

## 5. Execution Flow & Safety Pattern

```mermaid
sequenceDiagram
    participant Caller
    participant AMMPool
    participant Storage
    participant TokenA
    participant TokenB

    Caller->>AMMPool: swap_exact_tokens_for_tokens(...)
    AMMPool->>AMMPool: trader.require_auth() & validate inputs
    AMMPool->>Storage: enter_non_reentrant() [Temporary]
    AMMPool->>Storage: read_pool_info(), read_fee_rate()
    AMMPool->>AMMPool: quote_swap_output() & slippage check
    AMMPool->>Storage: write_pool_info() & extend_instance_ttl()
    AMMPool->>TokenA: transfer(trader -> pool, amount_in)
    AMMPool->>TokenB: transfer(pool -> trader, amount_out)
    AMMPool->>AMMPool: emit SwapEvent
    AMMPool->>Storage: exit_non_reentrant()
```
