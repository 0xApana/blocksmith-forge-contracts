# Simulate a Testnet swap with generated bindings

Use Node.js 22.21 or later, npm, rustup and Stellar CLI 30.1.0.
From the repository root, build the same ABI as the pool and generate the
workspace package before installing the example. The CLI prints a deprecation
warning for the TypeScript generator in this version. Generated files stay local.

```sh
rustup toolchain install 1.98.0 --profile minimal --target wasm32v1-none
cargo +1.98.0 build --locked --release --target wasm32v1-none
stellar contract bindings typescript --wasm target/wasm32v1-none/release/amm_pool.wasm --output-dir examples/typescript/bindings
cd examples/typescript
npm ci
npm run build
npm test
```

Use a funded **Testnet-only** trader with a balance of token A and an initialized
pool with liquidity. Obtain the pool ID and token decimals from the deployment
operator. The disposable verification instance is uninitialized. It cannot
provide a swap quote. Supply inputs in base units. Choose a nonzero minimum
output based on the current reserves, fee and your slippage tolerance.

In Bash, supply credentials only through the environment. The hidden prompt
keeps the secret out of command history. Never put a seed in a file or use a
production account.

```bash
export NETWORK=testnet
read -rp 'Testnet pool contract ID: ' POOL_ID
read -rsp 'Testnet trader secret: ' TRADER_SECRET
echo
export POOL_ID TRADER_SECRET
export AMOUNT_IN=10000 MIN_OUT=9800
unset SUBMIT
npm run swap
```

The client checks the network passphrase at a fixed Testnet RPC endpoint,
reads the pool and simulates token A to B. It uses the latest ledger sequence
plus 12 as the deadline. For equal reserves of 1,000,000 and a 30 bps fee the
example input quotes 9,871. Other pools can return less or reject the minimum.
Review the direction, amounts and quote. To sign and broadcast a fresh
simulation, then clear the secret, run:

```bash
SUBMIT=yes npm run swap
unset TRADER_SECRET
```

Simulation does not reserve liquidity. If submission fails, check the
transaction status and balances before retrying.
