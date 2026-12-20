//! Adversarial first-depositor share-inflation scenarios.
//!
//! The classic attack on a constant-product pool: the attacker makes the
//! smallest possible first deposit so one LP share backs almost nothing, then
//! inflates what that share is worth so a victim's deposit rounds down to zero
//! (or very few) shares, and the victim's tokens end up owned by the attacker.
//!
//! These tests run the attack two ways (pushing the price with swaps, and
//! donating tokens straight to the pool contract) and assert the exact outcome
//! of every step. Arithmetic is written out next to each assertion.
//!
//! Formulas used (see `contracts/amm_pool/src/math.rs`):
//! - first deposit: `liquidity = floor(sqrt(a * b))`, `MINIMUM_LIQUIDITY = 1_000`
//!   shares stay locked, the provider gets `liquidity - 1_000`.
//! - later deposit: the counterpart token rounds up,
//!   `used_b = ceil(used_a * reserve_b / reserve_a)`, and
//!   `shares = min(floor(used_a * supply / reserve_a), floor(used_b * supply / reserve_b))`.
//! - swap (30 bps fee):
//!   `out = floor(reserve_out * in * 9_970 / (reserve_in * 10_000 + in * 9_970))`.
//! - withdrawal: `floor(reserve * shares / supply)` per token; a zero payout on
//!   either side fails with `AmountOutTooSmall`.

use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

use amm_pool::{AMMPool, AMMPoolClient, ContractError};

const START_BALANCE: i128 = 10_000_000;

struct Scenario<'a> {
    pool_id: Address,
    pool: AMMPoolClient<'a>,
    token_a_id: Address,
    token_a: TokenClient<'a>,
    token_b: TokenClient<'a>,
    attacker: Address,
    victim: Address,
}

fn setup(env: &Env) -> Scenario<'_> {
    env.mock_all_auths();

    let admin = Address::generate(env);
    let issuer = Address::generate(env);
    let attacker = Address::generate(env);
    let victim = Address::generate(env);

    let token_a_id = env
        .register_stellar_asset_contract_v2(issuer.clone())
        .address();
    let token_b_id = env.register_stellar_asset_contract_v2(issuer).address();
    for actor in [&attacker, &victim] {
        StellarAssetClient::new(env, &token_a_id).mint(actor, &START_BALANCE);
        StellarAssetClient::new(env, &token_b_id).mint(actor, &START_BALANCE);
    }

    let pool_id = env.register_contract(None, AMMPool);
    let pool = AMMPoolClient::new(env, &pool_id);
    pool.initialize(&token_a_id, &token_b_id, &admin);

    Scenario {
        pool_id,
        pool,
        token_a: TokenClient::new(env, &token_a_id),
        token_b: TokenClient::new(env, &token_b_id),
        token_a_id,
        attacker,
        victim,
    }
}

impl Scenario<'_> {
    /// Attacker opens the pool with the smallest deposit the contract accepts.
    fn attacker_minimal_first_deposit(&self) {
        // floor(sqrt(1_000 * 1_000)) = 1_000 <= MINIMUM_LIQUIDITY -> rejected.
        assert_eq!(
            self.pool
                .try_add_liquidity(&self.attacker, &1_000, &1_000, &0, &0, &u32::MAX),
            Err(Ok(ContractError::InsufficientLiquidity))
        );

        // floor(sqrt(1_001 * 1_001)) = 1_001: 1_000 shares locked, 1 share to the attacker.
        let shares = self
            .pool
            .add_liquidity(&self.attacker, &1_001, &1_001, &0, &0, &u32::MAX);
        assert_eq!(shares, 1);
        let info = self.pool.get_pool_info();
        assert_eq!(
            (info.reserve_a, info.reserve_b, info.lp_token_supply),
            (1_001, 1_001, 1_001)
        );
    }

    fn balances(&self, who: &Address) -> (i128, i128) {
        (self.token_a.balance(who), self.token_b.balance(who))
    }

    fn reserves_and_supply(&self) -> (i128, i128, i128) {
        let info = self.pool.get_pool_info();
        (info.reserve_a, info.reserve_b, info.lp_token_supply)
    }
}

#[test]
fn test_first_depositor_share_inflation_via_swaps_is_not_profitable() {
    let env = Env::default();
    let s = setup(&env);
    s.attacker_minimal_first_deposit();

    // 1. Attacker pushes the price by selling 9_009 A.
    //    out = floor(1_001 * 9_009 * 9_970 / (1_001 * 10_000 + 9_009 * 9_970))
    //        = floor(89_910_729_930 / 99_829_730) = 900 B.
    //    Reserves become (1_001 + 9_009, 1_001 - 900) = (10_010, 101), so each of the
    //    1_001 shares now backs 10_010 / 1_001 = 10 A (it backed 1 A before).
    let out =
        s.pool
            .swap_exact_tokens_for_tokens(&s.attacker, &s.token_a_id, &9_009, &0, &u32::MAX);
    assert_eq!(out, 900);
    assert_eq!(s.reserves_and_supply(), (10_010, 101, 1_001));

    // 2. Victim deposits less than one share is worth.
    //    used = (9, ceil(9 * 101 / 10_010)) = (9, 1)
    //    shares = min(floor(9 * 1_001 / 10_010), floor(1 * 1_001 / 101)) = min(0, 9) = 0
    //    -> typed error, the whole call reverts and the victim keeps every token.
    assert_eq!(
        s.pool
            .try_add_liquidity(&s.victim, &9, &1, &0, &0, &u32::MAX),
        Err(Ok(ContractError::InsufficientLiquidity))
    );
    assert_eq!(s.balances(&s.victim), (START_BALANCE, START_BALANCE));
    assert_eq!(s.reserves_and_supply(), (10_010, 101, 1_001));

    // 3. A victim who expects the old 1:1 price can protect themselves with the
    //    minimum amounts: used_b would be ceil(1_000 * 101 / 10_010) = 11 < 1_000.
    assert_eq!(
        s.pool
            .try_add_liquidity(&s.victim, &1_000, &1_000, &0, &1_000, &u32::MAX),
        Err(Ok(ContractError::SlippageExceeded))
    );

    // 4. Victim deposits a small amount at the pushed price with no minimums.
    //    used_b = ceil(1_000 * 101 / 10_010) = ceil(10.09) = 11, so used = (1_000, 11).
    //    shares = min(floor(1_000 * 1_001 / 10_010), floor(11 * 1_001 / 101))
    //           = min(100, 109) = 100.
    let victim_shares = s
        .pool
        .add_liquidity(&s.victim, &1_000, &1_000, &0, &0, &u32::MAX);
    assert_eq!(victim_shares, 100);
    assert_eq!(
        s.balances(&s.victim),
        (START_BALANCE - 1_000, START_BALANCE - 11)
    );
    assert_eq!(s.reserves_and_supply(), (11_010, 112, 1_101));
    // Proportional: 100 / 1_101 of the supply for 1_000 / 11_010 of reserve A (equal
    // fractions, checked by cross-multiplying).
    assert_eq!(100 * 11_010, 1_000 * 1_101);

    // 5. The attacker cannot cash in. Their 1 share is worth
    //    (floor(11_010 / 1_101), floor(112 / 1_101)) = (10, 0), and a zero payout fails.
    //    Before the victim deposited it was worth (floor(10_010 / 1_001), floor(101 / 1_001))
    //    = (10, 0) as well: the victim's deposit added nothing to the attacker's claim.
    assert_eq!(
        s.pool
            .try_remove_liquidity(&s.attacker, &1, &0, &0, &u32::MAX),
        Err(Ok(ContractError::AmountOutTooSmall))
    );

    // 6. The victim exits straight away and gets back what they put in, less rounding.
    //    A: floor(11_010 * 100 / 1_101) = 1_000 (all of it)
    //    B: floor(112 * 100 / 1_101) = floor(10.17) = 10 (1 B short: the round-up in
    //       step 4 charged 11 for an exact need of 10.09, and the extra unit stays in the pool)
    let (out_a, out_b) = s
        .pool
        .remove_liquidity(&s.victim, &victim_shares, &0, &0, &u32::MAX);
    assert_eq!((out_a, out_b), (1_000, 10));
    assert_eq!(s.balances(&s.victim), (START_BALANCE, START_BALANCE - 1));
    assert_eq!(s.reserves_and_supply(), (10_010, 102, 1_001));

    // 7. Attacker totals: in 1_001 + 9_009 = 10_010 A and 1_001 B, out 900 B, and the
    //    one share still cannot be withdrawn: (floor(10_010 / 1_001), floor(102 / 1_001))
    //    = (10, 0). So the attacker is down 10_010 A and 101 B, and the 1 B the victim
    //    lost to rounding stays in the pool, mostly behind the 1_000 locked shares.
    assert_eq!(
        s.balances(&s.attacker),
        (START_BALANCE - 10_010, START_BALANCE - 101)
    );
    assert_eq!(
        s.pool
            .try_remove_liquidity(&s.attacker, &1, &0, &0, &u32::MAX),
        Err(Ok(ContractError::AmountOutTooSmall))
    );

    // Pool bookkeeping still matches the token balances it holds.
    let (reserve_a, reserve_b, _) = s.reserves_and_supply();
    assert_eq!(s.balances(&s.pool_id), (reserve_a, reserve_b));
}

#[test]
fn test_first_depositor_share_inflation_via_direct_transfer_is_not_profitable() {
    let env = Env::default();
    let s = setup(&env);
    s.attacker_minimal_first_deposit();

    // 1. Attacker donates 1_000_000 of each token straight to the pool contract,
    //    hoping to raise the value of their single share to ~1_000 of each token.
    let donation: i128 = 1_000_000;
    s.token_a.transfer(&s.attacker, &s.pool_id, &donation);
    s.token_b.transfer(&s.attacker, &s.pool_id, &donation);

    // The pool prices shares from its stored reserves, not its token balance, so
    // the donation is not counted: reserves stay (1_001, 1_001) and a share still
    // backs 1 A + 1 B.
    assert_eq!(s.reserves_and_supply(), (1_001, 1_001, 1_001));
    assert_eq!(s.balances(&s.pool_id), (1_001 + donation, 1_001 + donation));

    // 2. Victim deposits the smallest possible amount: 1 A + 1 B.
    //    used = (1, ceil(1 * 1_001 / 1_001)) = (1, 1)
    //    shares = min(floor(1 * 1_001 / 1_001), floor(1 * 1_001 / 1_001)) = 1
    //    Had the donation counted, this would be floor(1 * 1_001 / 1_001_001) = 0.
    assert_eq!(
        s.pool.add_liquidity(&s.victim, &1, &1, &0, &0, &u32::MAX),
        1
    );

    // 3. Victim deposits a further small amount: 1_000 A + 1_000 B.
    //    used = (1_000, ceil(1_000 * 1_002 / 1_002)) = (1_000, 1_000)
    //    shares = floor(1_000 * 1_002 / 1_002) = 1_000
    assert_eq!(
        s.pool
            .add_liquidity(&s.victim, &1_000, &1_000, &0, &0, &u32::MAX),
        1_000
    );
    assert_eq!(s.reserves_and_supply(), (2_002, 2_002, 2_002));

    // 4. Attacker withdraws their 1 share: floor(2_002 * 1 / 2_002) = 1 of each token.
    //    They put in 1_001 + 1_000_000 of each token and get 1 back.
    assert_eq!(
        s.pool.remove_liquidity(&s.attacker, &1, &0, &0, &u32::MAX),
        (1, 1)
    );
    assert_eq!(
        s.balances(&s.attacker),
        (
            START_BALANCE - 1_001 - donation + 1,
            START_BALANCE - 1_001 - donation + 1
        )
    );
    assert_eq!(s.reserves_and_supply(), (2_001, 2_001, 2_001));

    // 5. Victim withdraws all 1_001 shares: floor(2_001 * 1_001 / 2_001) = 1_001 of each,
    //    exactly the 1 + 1_000 deposited. No loss.
    assert_eq!(
        s.pool
            .remove_liquidity(&s.victim, &1_001, &0, &0, &u32::MAX),
        (1_001, 1_001)
    );
    assert_eq!(s.balances(&s.victim), (START_BALANCE, START_BALANCE));

    // Only the locked minimum remains in the books. The donation sits in the
    // contract's balance, outside the reserves, and no entrypoint pays it out.
    assert_eq!(s.reserves_and_supply(), (1_000, 1_000, 1_000));
    assert_eq!(s.balances(&s.pool_id), (1_000 + donation, 1_000 + donation));
}
