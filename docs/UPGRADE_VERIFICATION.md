# Checking a deployed pool's upgrade authority

This is a disposable, uninitialized [Testnet deployment](https://stellar.expert/explorer/testnet/tx/28476e36886eea8e2a256f6d3e0287f3d3a4feb1c5638762e6e23e2652aeb553).
Do not fund it or treat it as the project's official pool. The deployment
manifest remains unverified.

## Reproduce the check

Use the repository root and the [TypeScript example dependencies](../examples/typescript/README.md).
The reference release used the pool at
`9a483ea8eab3bea1ac1796de1955f3c7a9601286` with this PR's rustdoc additions.
The stable compiler used here was Rust 1.98.0 with the wasm32v1-none target.
The workspace default compiler and wasm32-unknown-unknown target may produce
different bytes. For another release, use its exact build inputs or obtain
its authenticated release artifact.

Here is the recorded terminal session. Replace the ID and artifact path
together when checking another instance. The ledger number will change.

```console
$ rustc +stable -V
rustc 1.98.0 (88d9e12ae 2026-08-18)
$ cargo +stable build --locked --release --target wasm32v1-none --quiet
$ shasum -a 256 target/wasm32v1-none/release/amm_pool.wasm
9e3c4a709ba84b06915af6a6da1c4b41ce5c128cf00feb195ef957120751eaba  target/wasm32v1-none/release/amm_pool.wasm
$ node examples/typescript/verify.mjs CAQI2NYMAUPEU2YJPPQYDOFAHRHLDJEWFSJCDFVNYGMO2MBZOD4YR6AZ target/wasm32v1-none/release/amm_pool.wasm
Testnet ledger 6346276
Executable contractExecutableWasm
Instance hash 9e3c4a709ba84b06915af6a6da1c4b41ce5c128cf00feb195ef957120751eaba
Artifact hash 9e3c4a709ba84b06915af6a6da1c4b41ce5c128cf00feb195ef957120751eaba
update_current_contract_wasm imports 0
```

## Interpret the evidence

1. The [read-only checker](../examples/typescript/verify.mjs) verifies the RPC
   network passphrase, reads the contract instance ledger entry and requires
   a direct Wasm executable. Stop on an archived or missing instance. A
   reference to another contract requires tracing that contract's authority.
2. The hash in that entry equals the SHA-256 of the local release file.
   Stop on a mismatch. Source review alone cannot identify the running code.
3. For the pinned [Soroban host interface](https://docs.rs/crate/soroban-env-common/21.2.1/source/env.json),
   module `l`, export `6` is `update_current_contract_wasm`. A contract
   replaces its own code through this host call. The matched module has no
   such import. Under this interface no account or contract, including the
   deployer or pool admin, can invoke a code replacement on this instance.
   Admin controls over fees, pausing and succession are separate. If the
   import exists in another artifact, trace every reachable call and its
   authorization checks, then resolve signer addresses, thresholds and any
   controlling contracts at the same ledger. The import alone identifies
   neither a reachable upgrade nor its authorizer.

This check trusts the Testnet RPC, compiler and supplied artifact. It does
not authenticate the build publisher, audit pool logic, identify future
protocol changes, or establish anything about a different deployment.
Repeat after network resets. See Stellar's [deployment verification guide](https://developers.stellar.org/docs/build/guides/conventions/verify-deployed-contract).
