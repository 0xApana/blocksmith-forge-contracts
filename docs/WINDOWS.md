# Windows Setup Guide

This guide explains how to build, test, and run the Blocksmith-Forge Contracts scripts on Windows.

> **Verification status (`TODO`)**: This guide was authored on Linux and has not yet been executed end-to-end on a native Windows host. Contributors running Windows 10/11 should record their Windows build number (from `winver`) and confirm each step after verifying it locally.

## Recommended environment: WSL2 (Ubuntu)

The repository scripts (`scripts/*.sh`) expect a POSIX-compatible `bash` shell with `sha256sum` (or `shasum`), `cut`, and Unix (`LF`) line endings. Using **WSL2** avoids Windows-specific path, line-ending, and MSVC linker symbol-limit issues when running Soroban host tests.

### 1. Enable WSL2 and install Ubuntu

In an elevated PowerShell window:

```powershell
wsl --install -d Ubuntu
```

Restart if prompted, then open the **Ubuntu** terminal and install base build tools:

```bash
sudo apt-get update && sudo apt-get install -y build-essential pkg-config libssl-dev curl git
```

### 2. Clone with Unix (`LF`) line endings

Clone inside the Linux filesystem (for example `~/src/...`, not `/mnt/c/...`) for best Cargo performance and consistent file permissions:

```bash
git clone https://github.com/blocksmith-forge/blocksmith-forge-contracts.git
cd blocksmith-forge-contracts
```

If you clone from Windows (Git Bash or native Git) instead of inside WSL2, ensure shell scripts keep `LF` line endings so `bash` does not fail with `\r: command not found`:

```bash
git config core.autocrlf input
```

### 3. Install the Rust toolchain from `rust-toolchain.toml`

Install `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

When you run `rustup show` inside the repository root, `rustup` automatically reads `rust-toolchain.toml` and installs the pinned Rust channel (`1.100.1`), components (`rustfmt`, `clippy`, `llvm-tools`), and Wasm target (`wasm32-unknown-unknown`):

```bash
rustup show
```

### 4. Install the Stellar CLI

Install `stellar-cli` via Cargo (or follow the official [Stellar CLI installation guide](https://developers.stellar.org/docs/tools/cli/install-cli)):

```bash
cargo install --locked stellar-cli
stellar --version
```

### 5. Run tests and build the Wasm contract

Run the full test suite and Wasm release build from the repository root:

```bash
cargo test --workspace --locked
cargo build --target wasm32-unknown-unknown --release --locked
```

### 6. Run the Testnet scripts

1. Create and fund a Testnet identity (for example `deployer`):

   ```bash
   stellar keys generate --global deployer --network testnet --fund
   ```

2. Export the required environment variables and run the deployment script:

   ```bash
   export STELLAR_NETWORK=testnet
   export STELLAR_ACCOUNT=deployer
   export TOKEN_A_ADDRESS=TODO_TOKEN_A
   export TOKEN_B_ADDRESS=TODO_TOKEN_B
   export ADMIN_ADDRESS="$(stellar keys address deployer)"
   ./scripts/deploy-testnet.sh
   ```

3. Once deployed and initialized, run the interaction script with the deployed contract ID and a near-term ledger sequence deadline:

   ```bash
   export POOL_CONTRACT_ID=TODO_POOL
   export LEDGER_DEADLINE=TODO_LEDGER_SEQUENCE
   ./scripts/interact-testnet.sh
   ```

## Alternative: Native Windows with Git Bash

If you cannot use WSL2, you can use **Git for Windows (Git Bash)** together with the MSVC Rust toolchain:

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload.
2. Install `rustup` via [rustup.rs](https://rustup.rs/) and run `rustup show` in the repository root to pick up `rust-toolchain.toml`.
3. Install `stellar-cli` (`cargo install --locked stellar-cli` or a prebuilt Windows release).
4. Clone with `LF` line endings (`git config core.autocrlf input`) and run the scripts from **Git Bash** (not PowerShell or `cmd.exe`). Git Bash includes `sha256sum`, and `scripts/deploy-testnet.sh` and `scripts/interact-testnet.sh` also fall back to `shasum -a 256` if needed.

### Known native Windows caveats

- **MSVC linker / symbol limits**: Soroban host tests link `soroban-env-host` and `soroban-sdk` `testutils`, which can hit Windows path-length limits or COFF/PDB linker limits on some MSVC toolchains. Enabling Windows Long Paths or running tests inside WSL2 avoids these issues.
- **Line endings (`CRLF` vs `LF`)**: If `core.autocrlf=true` converts `scripts/*.sh` to `CRLF`, `bash` will fail on `set -euo pipefail`. Re-checkout with `LF` line endings or run `dos2unix scripts/*.sh`.
- **Make / Just**: `make` is not bundled with Git Bash by default; run the underlying `cargo` and `./scripts/*.sh` commands directly, or install `just` (`cargo install --locked just`).
