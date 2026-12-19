---
id: b1-21
title: "Add Markdown lint and link checking for documentation"
labels: ci, docs, good first issue
wave: 2
difficulty: easy
effort: 2 h
---

## Context
The repository has many Markdown documents (README, ARCHITECTURE, SECURITY, API reference, drafts under `issues/`) with cross-links, and the docs are published through GitHub Pages (`pages.yml`). Broken links and formatting drift are not checked.

## Work
Add `markdownlint` (with a minimal committed config) and a link checker (for example `lychee`) as a CI job. Fix or explicitly allow-list any findings.

## Acceptance criteria
- The job runs on pull requests and passes.
- The config files are committed and documented in `CONTRIBUTING.md`.
