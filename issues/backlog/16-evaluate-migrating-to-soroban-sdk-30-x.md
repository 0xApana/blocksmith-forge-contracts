---
id: b1-16
title: "Evaluate migrating to soroban-sdk 30.x"
labels: enhancement, help wanted
wave: 2
difficulty: hard
effort: 6-10 h
---

## Context
The workspace pins `soroban-sdk = "=21.7.7"` (root `Cargo.toml`). Dependabot has opened a branch proposing `soroban-sdk` 30.0.0 (`dependabot/cargo/soroban-sdk-30.0.0`). A major jump like this may change the contract macros, test utilities, event APIs, and the recommended Wasm build target, and may affect the `cargo audit` / `deny` exceptions documented in `SECURITY.md`.

## Work
1. Read the SDK changelog between 21.7.7 and 30.x and list breaking changes that affect this crate.
2. Try the upgrade on a branch; fix compile errors and test failures.
3. Check whether the Wasm target or Stellar CLI build command changes, and update `rust-toolchain.toml`, CI, scripts and docs accordingly.
4. Re-run `cargo audit` and `cargo deny`; report whether the `RUSTSEC-2026-0387` exception is still needed.
5. Report Wasm size and benchmark differences.

## Acceptance criteria
- A PR (or a written report if blocked) with the list of breaking changes and their resolution.
- All CI jobs pass, or each failure is explained.
- No behaviour change to the contract's public interface.
