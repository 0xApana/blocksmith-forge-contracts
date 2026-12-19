---
id: b1-05
title: "Test and decide the edge cases of the two-step admin transfer"
labels: tests, security
wave: 1
difficulty: medium
effort: 3 h
existing: 74
---

## Context
`propose_admin` overwrites any existing pending admin, and there is no way to cancel a pending transfer. Behaviour for these cases is not covered by a test or documented.

## Work
Add tests documenting current behaviour for: proposing twice (second overwrites first), proposing the current admin, accepting after the pending address was overwritten, accepting twice, and the old admin acting after `accept_admin`.
Then add a short "design note" in the PR or in `ARCHITECTURE.md` stating whether a `cancel_admin_transfer` entrypoint is wanted (yes/no with reasoning). Do not implement it in this issue.

## Acceptance criteria
- Each case above has a test asserting the exact result.
- The design note is written; any follow-up implementation is a separate issue.
