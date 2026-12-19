---
id: b1-19
title: "Harden CI triggers and action pinning"
labels: ci, security
wave: 2
difficulty: easy
effort: 2 h
hold: "Action pinning overlaps #28. Rewrite as a CI-trigger-only issue (push on main), then remove this line."
---

## Context
`ci.yml` triggers on every `push` and also on `pull_request`, so a PR branch runs the whole pipeline twice. Third-party actions are referenced by version tag (for example `actions/checkout@v4`, `Swatinem/rust-cache@v2`) rather than by commit SHA.

## Work
1. Restrict the `push` trigger to `main` (PRs are covered by `pull_request`) in `ci.yml`.
2. Pin each action to a full commit SHA with a trailing comment naming the version, across all files in `.github/workflows/`, and confirm Dependabot still updates them (`.github/dependabot.yml`).

## Acceptance criteria
- Pipeline runs once per PR update.
- Every `uses:` line is pinned to a SHA.
- All workflows still pass.
