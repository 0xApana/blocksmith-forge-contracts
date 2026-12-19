---
id: b1-13
title: "Make the testnet scripts portable (replace sha256sum)"
labels: enhancement, good first issue
wave: 1
difficulty: easy
effort: 1-2 h
---

## Context
`scripts/deploy-testnet.sh` and `interact-testnet.sh` derive marker file names with `sha256sum`, which is not installed by default on macOS (it provides `shasum -a 256`).

## Work
Add a small helper (for example `sha256_hex`) that uses `sha256sum` when available and falls back to `shasum -a 256`, and use it in both scripts. Keep the marker file naming identical so existing marker files remain valid.

## Acceptance criteria
- Scripts work on Linux and macOS.
- Marker file names are unchanged on Linux.
- ShellCheck (see the ShellCheck issue) reports no new warnings.
