---
id: b1-20
title: "Enable the missing_docs lint and build rustdoc in CI"
labels: ci, docs
wave: 2
difficulty: easy
effort: 2 h
hold: "rustdoc in CI shipped in #64. Rewrite as a missing_docs lint-only issue, then remove this line."
---

## Context
Public items in `contracts/amm_pool/src/` have rustdoc comments, but nothing enforces it, and broken intra-doc links (for example `[`Self::accept_admin`]`) would not be caught.

## Work
Add `#![warn(missing_docs)]` (or `deny`) for the crate if it compiles cleanly, add any missing docs, and add a CI step running `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`.

## Acceptance criteria
- The doc build job passes with warnings denied.
- Missing documentation on public items is fixed, with no behaviour changes.
