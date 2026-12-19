---
id: b1-12
title: "Add ShellCheck for the deployment scripts to CI"
labels: ci, good first issue
wave: 1
difficulty: easy
effort: 1-2 h
existing: 33
---

## Context
`scripts/deploy-testnet.sh`, `interact-testnet.sh` and `demo-testnet.sh` are bash scripts that handle environment variables and marker files. They are not linted in `.github/workflows/ci.yml`.

## Work
Add a `shellcheck` job (for example via `ludeeus/action-shellcheck` or by installing `shellcheck`) that checks `scripts/*.sh`. Fix any warnings it reports in the scripts, without changing behaviour.

## Acceptance criteria
- The job runs on push and pull requests and passes.
- Any `# shellcheck disable` has a one-line justification.
