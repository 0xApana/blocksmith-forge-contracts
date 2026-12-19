# Issue backlog

Source files for GitHub issues, created by `scripts/sync-issues.py` (or the
"Sync backlog issues" workflow in the Actions tab). The sync only creates
missing issues and never edits existing ones, so contributor changes are kept.

- Add a new issue: copy any file here, change `id`, `title`, `labels`, body.
- `existing: N` marks a file as already posted as issue #N.
- `hold: "reason"` stops a file from being posted until the line is removed.
- Preview: `python3 scripts/sync-issues.py` (dry run). Create: add `--apply`.
