# Branch Protection — CI and Code Review Requirements

This document defines the branch protection rules required for the `main` branch
of the Blocksmith Forge contracts repository.

## Required Branch Protection Settings

Configure these settings in the GitHub repository under
**Settings → Branches → Branch protection rules** for the `main` branch:

| Setting | Required Value | Reason |
|---------|---------------|--------|
| Require a pull request before merging | **Enabled** | No direct pushes to `main` |
| Require approvals | **1** | At least one maintainer review |
| Dismiss stale approvals when new commits are pushed | **Enabled** | Reviews must reflect the latest code |
| Require review from Code Owners | **Disabled** (optional) | Optional; enable if codeowners file is added |
| Require status checks to pass before merging | **Enabled** | CI must be green |
| Require branches to be up to date before merging | **Enabled** | Prevents merge conflicts with stale PRs |
| Require conversation resolution before merging | **Enabled** | All review comments must be addressed |
| Include administrators | **Enabled** | Maintainers are subject to the same rules |
| Restrict pushes | **Maintainers only** | Only repository maintainers can push |
| Allow force pushes | **Disabled** | Preserves commit history |
| Allow deletions | **Disabled** | Prevents accidental branch deletion |

## Required Status Checks

The following CI jobs from `.github/workflows/ci.yml` must pass:

- **Format** (`cargo fmt --all -- --check`)
- **Clippy** (`cargo clippy --workspace --all-targets --locked`)
- **Test** (`cargo test --workspace --locked`)
- **Build Wasm** (`cargo build --target wasm32-unknown-unknown --release`)
- **Coverage** (`cargo llvm-cov`)
- **Dependency Audit** (`cargo audit`)
- **Dependency Policy** (`cargo deny`)
- **Contract Benchmarks** (`cargo test -p amm_pool --test benchmark --ignored`)

The `pages.yml` ("Publish documentation") job is **not** required for merging
(updates docs only).

## How to Apply

These settings are configured through the GitHub web UI, not via repository
files. A repository maintainer with admin access must:

1. Go to **Settings → Branches → Add branch protection rule**
2. Enter `main` as the branch name pattern
3. Enable the settings listed above
4. Add the required status checks (they appear after the first CI run)
5. Click **Save changes**

## Verification

After enabling, create a test PR with a trivial change (e.g. a comment) and
confirm that:

- The PR cannot be merged without an approval
- The PR cannot be merged while CI checks are failing
- A maintainer can approve and merge once all checks pass
