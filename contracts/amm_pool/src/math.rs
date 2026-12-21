//! Checked constant-product AMM arithmetic and validation helpers.

use crate::errors::ContractError;
use crate::types::PoolInfo;

/// Default swap fee in basis points (`0.30%`).
pub const DEFAULT_FEE_BPS: u32 = 30;
/// Maximum configurable swap fee in basis points (`10.00%`).
pub const MAX_FEE_BPS: u32 = 1_000;
/// Basis points denominator (`100.00%`).
pub const BPS_DENOMINATOR: i128 = 10_000;
/// Minimum LP shares permanently locked in `lp_token_supply` on pool creation.
pub const MINIMUM_LIQUIDITY: i128 = 1_000;

/// Result of computing matched deposit amounts and minted LP shares.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct DepositQuote {
    /// Exact amount of token A to transfer from the provider.
    pub used_a: i128,
    /// Exact amount of token B to transfer from the provider.
    pub used_b: i128,
    /// LP shares credited to the provider.
    pub lp_tokens: i128,
    /// Total LP supply after minting (includes `MINIMUM_LIQUIDITY` on first deposit).
    pub new_lp_supply: i128,
}

/// Ensures `amount` is strictly positive (`> 0`).
///
/// # Examples
///
/// ```
/// use amm_pool::math::validate_positive_amount;
/// assert_eq!(validate_positive_amount(5), Ok(()));
/// ```
pub fn validate_positive_amount(amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Err(ContractError::InvalidAmount);
    }
    Ok(())
}

/// Computes `left + right`, returning [`ContractError::ArithmeticOverflow`] on overflow.
///
/// # Examples
///
/// ```
/// use amm_pool::math::checked_add;
/// assert_eq!(checked_add(40, 2), Ok(42));
/// ```
pub fn checked_add(left: i128, right: i128) -> Result<i128, ContractError> {
    left.checked_add(right)
        .ok_or(ContractError::ArithmeticOverflow)
}

/// Computes `left - right`, returning [`ContractError::ArithmeticOverflow`] on underflow.
///
/// # Examples
///
/// ```
/// use amm_pool::math::checked_sub;
/// assert_eq!(checked_sub(10, 3), Ok(7));
/// ```
pub fn checked_sub(left: i128, right: i128) -> Result<i128, ContractError> {
    left.checked_sub(right)
        .ok_or(ContractError::ArithmeticOverflow)
}

/// Computes `left * right`, returning [`ContractError::ArithmeticOverflow`] on overflow.
///
/// # Examples
///
/// ```
/// use amm_pool::math::checked_mul;
/// assert_eq!(checked_mul(6, 7), Ok(42));
/// ```
pub fn checked_mul(left: i128, right: i128) -> Result<i128, ContractError> {
    left.checked_mul(right)
        .ok_or(ContractError::ArithmeticOverflow)
}

/// Computes `left / right`, rejecting zero divisors with [`ContractError::DivisionByZero`].
///
/// # Examples
///
/// ```
/// use amm_pool::math::checked_div;
/// assert_eq!(checked_div(17, 5), Ok(3));
/// ```
pub fn checked_div(left: i128, right: i128) -> Result<i128, ContractError> {
    if right == 0 {
        return Err(ContractError::DivisionByZero);
    }
    left.checked_div(right)
        .ok_or(ContractError::ArithmeticOverflow)
}

/// Computes `floor(sqrt(value))` for non-negative `i128` inputs without multiplication overflow.
///
/// # Examples
///
/// ```
/// use amm_pool::math::integer_sqrt;
/// assert_eq!(integer_sqrt(99), 9);
/// ```
pub fn integer_sqrt(value: i128) -> i128 {
    if value <= 0 {
        return 0;
    }
    let mut low = 1i128;
    // `sqrt(value) < 2^ceil(bits/2)`, where `bits` is value's bit length. Starting the
    // search from this bound instead of `value` itself roughly halves the number of
    // iterations (e.g. ~64 instead of ~127 for `i128::MAX`) without changing the result.
    let bits = i128::BITS - value.leading_zeros();
    let mut high = 1i128 << bits.div_ceil(2);
    let mut result = 0i128;
    while low <= high {
        let mid = low + (high - low) / 2;
        if mid <= value / mid {
            result = mid;
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    result
}

/// Computes matched deposit amounts and LP shares for an initial or subsequent deposit.
///
/// The initial LP supply is `floor(sqrt(amount_a * amount_b))`; subsequent minting
/// rounds down so existing LPs are not diluted. For subsequent deposits, the
/// reserve-matched input amount rounds up so the pool does not accept less than
/// the proportional reserve value required for the chosen limiting token.
///
/// # Examples
///
/// ```
/// use amm_pool::math::quote_deposit;
/// use amm_pool::PoolInfo;
/// use soroban_sdk::{testutils::Address as _, Address, Env};
/// let env = Env::default();
/// let pool = PoolInfo {
///     token_a: Address::generate(&env),
///     token_b: Address::generate(&env),
///     reserve_a: 0,
///     reserve_b: 0,
///     total_liquidity: 0,
///     lp_token_supply: 0,
/// };
/// let quote = quote_deposit(&pool, 4_000, 9_000).unwrap();
/// assert_eq!(quote.new_lp_supply, 6_000);
/// assert_eq!(quote.lp_tokens, 5_000); // 1,000 shares stay locked.
/// ```
pub fn quote_deposit(
    pool_info: &PoolInfo,
    amount_a: i128,
    amount_b: i128,
) -> Result<DepositQuote, ContractError> {
    if pool_info.lp_token_supply == 0 {
        if pool_info.reserve_a != 0 || pool_info.reserve_b != 0 {
            return Err(ContractError::InvalidReserve);
        }
        let product = checked_mul(amount_a, amount_b)?;
        let liquidity = integer_sqrt(product);
        if liquidity <= MINIMUM_LIQUIDITY {
            return Err(ContractError::InsufficientLiquidity);
        }
        // Permanently lock MINIMUM_LIQUIDITY in lp_token_supply so the pool cannot
        // be drained back to 0 supply and manipulated via share-inflation attacks.
        let lp_tokens = checked_sub(liquidity, MINIMUM_LIQUIDITY)?;
        return Ok(DepositQuote {
            used_a: amount_a,
            used_b: amount_b,
            lp_tokens,
            new_lp_supply: liquidity,
        });
    }

    if pool_info.reserve_a <= 0 || pool_info.reserve_b <= 0 {
        return Err(ContractError::InvalidReserve);
    }

    let (used_a, used_b) =
        compute_optimal_amounts(amount_a, amount_b, pool_info.reserve_a, pool_info.reserve_b)?;

    // Both proportional share estimates round down; minting the smaller estimate
    // favors the pool and prevents an LP from receiving excess shares.
    let ratio_a = checked_div(
        checked_mul(used_a, pool_info.lp_token_supply)?,
        pool_info.reserve_a,
    )?;
    let ratio_b = checked_div(
        checked_mul(used_b, pool_info.lp_token_supply)?,
        pool_info.reserve_b,
    )?;
    let lp_tokens = ratio_a.min(ratio_b);
    if lp_tokens <= 0 {
        return Err(ContractError::InsufficientLiquidity);
    }

    Ok(DepositQuote {
        used_a,
        used_b,
        lp_tokens,
        new_lp_supply: checked_add(pool_info.lp_token_supply, lp_tokens)?,
    })
}

/// Matches `(amount_a, amount_b)` to the reserve ratio without exceeding either input.
///
/// The required counterpart token rounds up, favoring the pool by avoiding
/// underpayment caused by integer truncation.
fn compute_optimal_amounts(
    amount_a: i128,
    amount_b: i128,
    reserve_a: i128,
    reserve_b: i128,
) -> Result<(i128, i128), ContractError> {
    let optimal_b = div_ceil(checked_mul(amount_a, reserve_b)?, reserve_a)?;
    if optimal_b <= amount_b {
        if optimal_b <= 0 {
            return Err(ContractError::InvalidPoolRatio);
        }
        return Ok((amount_a, optimal_b));
    }

    let optimal_a = div_ceil(checked_mul(amount_b, reserve_a)?, reserve_b)?;
    if optimal_a <= 0 {
        return Err(ContractError::InvalidPoolRatio);
    }
    Ok((optimal_a, amount_b))
}

/// Computes underlying token withdrawal amounts for burning `lp_token_amount` shares.
///
/// Both payouts round down, favoring the pool and ensuring withdrawals never
/// transfer more than the burned shares' proportional reserves.
///
/// # Examples
///
/// ```
/// use amm_pool::math::quote_withdrawal;
/// assert_eq!(quote_withdrawal(20_000, 40_000, 10_000, 500), Ok((1_000, 2_000)));
/// ```
pub fn quote_withdrawal(
    reserve_a: i128,
    reserve_b: i128,
    lp_token_supply: i128,
    lp_token_amount: i128,
) -> Result<(i128, i128), ContractError> {
    if lp_token_supply <= 0 || reserve_a <= 0 || reserve_b <= 0 {
        return Err(ContractError::InvalidReserve);
    }

    let amount_a = checked_div(checked_mul(reserve_a, lp_token_amount)?, lp_token_supply)?;
    let amount_b = checked_div(checked_mul(reserve_b, lp_token_amount)?, lp_token_supply)?;
    if amount_a <= 0 || amount_b <= 0 {
        return Err(ContractError::AmountOutTooSmall);
    }
    if amount_a > reserve_a || amount_b > reserve_b {
        return Err(ContractError::InvalidReserve);
    }

    Ok((amount_a, amount_b))
}

/// Computes the constant-product swap output using exact basis-point fee scaling.
///
/// The output rounds down, favoring the pool. This exact-input interface has no
/// inverse quote; any future exact-output interface must round required inputs up.
///
/// Formula:
/// `amount_out = floor((output_reserve * amount_in * (10_000 - fee_rate)) / (input_reserve * 10_000 + amount_in * (10_000 - fee_rate)))`
///
/// # Examples
///
/// ```
/// use amm_pool::math::quote_swap_output;
/// use amm_pool::ContractError;
/// assert_eq!(quote_swap_output(1_000_000, 1_000_000, 10_000, 30), Ok(9_871));
/// assert_eq!(quote_swap_output(0, 1_000_000, 10_000, 30), Err(ContractError::InvalidReserve));
/// ```
pub fn quote_swap_output(
    input_reserve: i128,
    output_reserve: i128,
    amount_in: i128,
    fee_rate: u32,
) -> Result<i128, ContractError> {
    if input_reserve <= 0 || output_reserve <= 0 {
        return Err(ContractError::InvalidReserve);
    }
    if fee_rate > MAX_FEE_BPS {
        return Err(ContractError::InvalidFeeRate);
    }

    let fee_multiplier = checked_sub(BPS_DENOMINATOR, i128::from(fee_rate))?;
    let amount_in_with_fee = checked_mul(amount_in, fee_multiplier)?;
    if amount_in_with_fee <= 0 {
        return Err(ContractError::InvalidAmount);
    }

    let numerator = checked_mul(output_reserve, amount_in_with_fee)?;
    let scaled_reserve = checked_mul(input_reserve, BPS_DENOMINATOR)?;
    let denominator = checked_add(scaled_reserve, amount_in_with_fee)?;
    let amount_out = checked_div(numerator, denominator)?;

    if amount_out <= 0 {
        return Err(ContractError::InvalidOutput);
    }
    if amount_out >= output_reserve {
        return Err(ContractError::InvalidReserve);
    }

    Ok(amount_out)
}

fn div_ceil(numerator: i128, denominator: i128) -> Result<i128, ContractError> {
    let quotient = checked_div(numerator, denominator)?;
    if numerator % denominator == 0 {
        Ok(quotient)
    } else {
        checked_add(quotient, 1)
    }
}
