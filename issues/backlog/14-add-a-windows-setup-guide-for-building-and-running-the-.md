---
id: b1-14
title: "Add a Windows setup guide for building and running the scripts"
labels: docs, good first issue
wave: 1
difficulty: easy
effort: 2 h
---

## Context
The README quick start and the scripts assume a bash environment. Contributors on Windows will hit problems (line endings, missing `sha256sum`, Rust linker symbol limits when running host tests with the Soroban test utilities).

## Work
Add `docs/WINDOWS.md` explaining: using WSL2 or Git Bash, installing the Rust toolchain from `rust-toolchain.toml`, installing the Stellar CLI, how to run `cargo test --workspace --locked`, and how to run the Testnet scripts. Document only steps you have actually run, noting your Windows version. Link it from the README.

## Acceptance criteria
- Another contributor can follow it from a clean machine.
- No claim that was not verified.
