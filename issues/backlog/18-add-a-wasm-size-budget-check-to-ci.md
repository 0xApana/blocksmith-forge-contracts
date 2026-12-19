---
id: b1-18
title: "Add a Wasm size budget check to CI"
labels: ci, help wanted
wave: 2
difficulty: easy
effort: 2 h
---

## Context
The `build` job in `.github/workflows/ci.yml` only verifies that `amm_pool.wasm` exists (`ls -lh`). A change that bloats the contract would pass unnoticed, and Soroban has a contract size limit.

## Work
Record the current optimized Wasm size, set a budget with reasonable headroom (document how it was chosen), and fail the job if the built Wasm exceeds it. Print the size in the job summary.

## Acceptance criteria
- The budget and its rationale are documented in `docs/BENCHMARKS.md`.
- The job fails when the budget is exceeded (demonstrate in the PR description).
