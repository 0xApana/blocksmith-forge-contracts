---
id: b1-04
title: "Include the previous admin in the \"admin transfer completed\" event"
labels: enhancement, security, help wanted
wave: 1
difficulty: medium
effort: 2-3 h
existing: 73
---

## Context
In `contracts/amm_pool/src/lib.rs`, `accept_admin` ends with:

    events::emit_admin_event(&env, new_admin.clone(), new_admin, false);

so the completion event carries the new admin in both positions and the previous admin is not recorded. An indexer or auditor reading events cannot tell who handed over control. (The proposal event does carry both addresses.)

## Work
1. Read the previous admin before `write_admin` in `accept_admin` and emit it as the "from" address.
2. Check `events.rs` and `types.rs` (`AdminEvent`) docs, and update `docs/API_REFERENCE.md` and `CHANGELOG.md`.
3. Update `test_two_step_admin_transfer_and_authentication` to assert the event payload.

## Acceptance criteria
- The completion event contains previous admin and new admin.
- The event change is called out in the changelog as an event-schema change.
- All existing tests pass.

## Out of scope
Any other event changes.
