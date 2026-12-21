//! Shared test setup for `tests/integration.rs` and `tests/benchmark.rs`.

use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

use amm_pool::{AMMPool, AMMPoolClient};

/// A freshly registered pair of Stellar asset contracts and an unregistered
/// `AMMPool` instance, ready for `initialize`.
#[allow(dead_code)]
pub struct TestContext {
    pub env: Env,
    pub admin: Address,
    pub token_a_id: Address,
    pub token_b_id: Address,
    pub pool_id: Address,
}

#[allow(dead_code)]
impl TestContext {
    pub fn token_a(&self) -> TokenClient<'_> {
        TokenClient::new(&self.env, &self.token_a_id)
    }

    pub fn token_b(&self) -> TokenClient<'_> {
        TokenClient::new(&self.env, &self.token_b_id)
    }

    pub fn sac_a(&self) -> StellarAssetClient<'_> {
        StellarAssetClient::new(&self.env, &self.token_a_id)
    }

    pub fn sac_b(&self) -> StellarAssetClient<'_> {
        StellarAssetClient::new(&self.env, &self.token_b_id)
    }

    pub fn pool(&self) -> AMMPoolClient<'_> {
        AMMPoolClient::new(&self.env, &self.pool_id)
    }

    /// Mints `amount_a` of token A and `amount_b` of token B to `actor`.
    pub fn mint(&self, actor: &Address, amount_a: i128, amount_b: i128) {
        self.sac_a().mint(actor, &amount_a);
        self.sac_b().mint(actor, &amount_b);
    }
}

/// Registers two Stellar asset contracts and an unregistered pool contract,
/// with `mock_all_auths` already enabled. Does not call `initialize`.
#[allow(dead_code)]
pub fn setup() -> TestContext {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let issuer = Address::generate(&env);
    let token_a_id = env
        .register_stellar_asset_contract_v2(issuer.clone())
        .address();
    let token_b_id = env.register_stellar_asset_contract_v2(issuer).address();
    let pool_id = env.register_contract(None, AMMPool);

    TestContext {
        env,
        admin,
        token_a_id,
        token_b_id,
        pool_id,
    }
}

/// Like [`setup`], but also calls `initialize` on the pool with a fresh admin.
#[allow(dead_code)]
pub fn setup_initialized() -> TestContext {
    let ctx = setup();
    ctx.pool()
        .initialize(&ctx.token_a_id, &ctx.token_b_id, &ctx.admin);
    ctx
}
