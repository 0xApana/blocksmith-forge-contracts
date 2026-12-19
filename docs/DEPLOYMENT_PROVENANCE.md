# Deployment Provenance and Verification

`deployments.json` records deployed contract metadata alongside a non-secret `provenance` block so anyone can trace a deployed contract back to the exact Git commit, Rust toolchain, build command, and Wasm artifact SHA-256 hash.

All fields in `deployments.json` remain `TODO` until a real deployment is executed and independently verified. No secret keys, seeds, `.env` contents, or credentials are recorded in `deployments.json`, `scripts/deploy-testnet.sh`, or the local `target/` provenance output.

## Provenance Schema (`deployments.json`)

| Field | Description |
| --- | --- |
| `provenance.source_commit` | Full 40-character Git commit SHA of a clean checkout (`git rev-parse HEAD`). |
| `provenance.rust_toolchain` | Exact `rustc --version` output used to compile the Wasm artifact (matching `rust-toolchain.toml`). |
| `provenance.build_command` | Exact Cargo build invocation (`cargo build --target wasm32-unknown-unknown --release --locked`). |
| `provenance.wasm_artifact` | Repository-relative path to the exact Wasm file submitted to `stellar contract deploy` (`target/wasm32-unknown-unknown/release/amm_pool.wasm`). |
| `provenance.wasm_sha256` | Lowercase hexadecimal SHA-256 digest of `provenance.wasm_artifact`, computed from the exact binary submitted for deployment. |

## How the Deployment Script Captures Provenance

When `./scripts/deploy-testnet.sh` builds and deploys a new contract instance:

1. It compiles the release Wasm artifact using `cargo build --target wasm32-unknown-unknown --release --locked`.
2. It computes `wasm_sha256` directly from `target/wasm32-unknown-unknown/release/amm_pool.wasm` — the exact file passed to `stellar contract deploy --wasm`.
3. It records `source_commit` (appending `-dirty` and emitting a warning if `git status --porcelain` is non-empty), `rust_toolchain` (`rustc --version`), and `build_command`.
4. After deployment succeeds, it prints the non-secret provenance summary to stdout and writes a non-secret JSON copy under gitignored `target/pool-<key>.provenance.json`.
5. After verifying the on-chain addresses and transaction hashes, the deployer copies the verified non-secret values into `deployments.json` (never from a `-dirty` working tree).

## Independent Verification Steps

To independently verify a recorded deployment against a locally reproducible build:

1. **Check out the exact source commit** in a clean working tree:

   ```bash
   git fetch origin
   git checkout <source_commit>
   git status --porcelain
   ```

   Confirm `git status --porcelain` produces no output.

2. **Verify the pinned Rust toolchain** from `rust-toolchain.toml`:

   ```bash
   rustup show
   rustc --version
   ```

   Confirm `rustc --version` matches `provenance.rust_toolchain` in `deployments.json`.

3. **Run the exact recorded build command**:

   ```bash
   cargo build --target wasm32-unknown-unknown --release --locked
   ```

4. **Compute and compare the SHA-256 hash** of the built artifact:

   On Linux:

   ```bash
   sha256sum target/wasm32-unknown-unknown/release/amm_pool.wasm
   ```

   On macOS:

   ```bash
   shasum -a 256 target/wasm32-unknown-unknown/release/amm_pool.wasm
   ```

   Confirm the resulting digest matches `provenance.wasm_sha256` in `deployments.json`.

5. **Compare against the on-chain contract bytecode** (optional, requires `stellar-cli` and network access):

   Fetch the deployed Wasm bytecode for the recorded `contract.address` on the recorded `network` and verify that its SHA-256 hash also matches `provenance.wasm_sha256`.

## Expected Limitations

- **Host and toolchain sensitivity**: Even with `rust-toolchain.toml` and `Cargo.lock` (`--locked`), Rust Wasm output is not guaranteed to be bit-for-bit identical across different host operating systems, CPU architectures, or toolchain patch versions. Reproducing the exact SHA-256 hash may require matching the deployer's host OS/architecture and `rustc --version`.
- **Clean working tree requirement**: If a build was produced from a dirty working tree (`-dirty`), uncommitted local changes cannot be reproduced from `source_commit` alone. Production/public deployments should only be recorded from a clean commit.
- **No post-processing assumptions**: If an external optimizer (such as `wasm-opt` / `stellar contract optimize`) is ever introduced, `build_command`, `wasm_artifact`, and `wasm_sha256` must reflect the post-processed artifact actually submitted for deployment.
- **Point-in-time build verification**: Matching `wasm_sha256` proves what code was compiled and submitted at deployment time; it does not by itself verify runtime pool initialization parameters (`token_a`, `token_b`, `admin`) or ongoing ledger state, which must be checked on-chain.
