---
id: b1-15
title: "Add --help and a dry-run mode to deploy-testnet.sh"
labels: enhancement, good first issue
wave: 1
difficulty: easy
effort: 2 h
hold: "--help already shipped (#63, PR #80). Rewrite as a dry-run-only issue, then remove this line."
---

## Context
`scripts/deploy-testnet.sh` is configured only through environment variables and gives no usage text. A mistyped variable can lead to a real deployment.

## Work
Add `-h/--help` printing the supported environment variables, and `--dry-run` printing the commands that would run (build, deploy, initialize) without executing network calls. Document both in the README quick start.

## Acceptance criteria
- `--help` lists every variable the script reads.
- `--dry-run` makes no network call and creates no marker files.
- Default behaviour with no flags is unchanged.
