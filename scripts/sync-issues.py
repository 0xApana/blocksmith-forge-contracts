#!/usr/bin/env python3
"""Create GitHub issues from the Markdown files in issues/backlog/.

Safe by design:
  * Dry run by default. Nothing is created unless --apply is passed.
  * Create-only. Existing issues are never edited, relabelled or reopened, so
    changes made by contributors are preserved.
  * Idempotent. A file is skipped when an issue (open or closed) already carries
    its hidden marker or has the same title, or when the file sets `existing:`
    (a manually mapped issue number) or `hold:` (a reason to wait).

File format (issues/backlog/NN-slug.md):

    ---
    id: b1-11                  # unique, stable; written into the issue as a marker
    title: "Issue title"       # JSON string
    labels: tests, help wanted # comma separated
    wave: 1                    # optional, used by --wave
    existing: 70               # optional: already on GitHub, skip
    hold: "reason"             # optional: do not post yet
    ---

    Markdown body...

Usage:
  scripts/sync-issues.py                      # dry run, all waves
  scripts/sync-issues.py --wave 1 --apply     # create missing wave 1 issues
  scripts/sync-issues.py --only b1-11 --apply
Auth: GH_TOKEN / GITHUB_TOKEN, else `gh auth token`. Repo: GITHUB_REPOSITORY,
else --repo owner/name, else parsed from `git remote get-url origin`.
Standard library only.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

BACKLOG = Path(__file__).resolve().parent.parent / "issues" / "backlog"
MARKER = "<!-- forge-issue-id: {} -->"
MARKER_RE = re.compile(r"<!-- forge-issue-id: ([A-Za-z0-9_.-]+) -->")
API = "https://api.github.com"


def parse_file(path):
    text = path.read_text(encoding="utf-8")
    m = re.match(r"---\n(.*?)\n---\n(.*)\Z", text, re.S)
    if not m:
        raise ValueError(f"{path.name}: missing front matter")
    meta = {}
    for line in m.group(1).splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep:
            raise ValueError(f"{path.name}: bad front matter line: {line!r}")
        value = value.strip()
        if value.startswith('"'):
            value = json.loads(value)
        meta[key.strip()] = value
    for required in ("id", "title"):
        if not meta.get(required):
            raise ValueError(f"{path.name}: missing '{required}'")
    meta["labels"] = [x.strip() for x in meta.get("labels", "").split(",") if x.strip()]
    meta["body"] = m.group(2).strip()
    meta["file"] = path.name
    return meta


def load_all():
    issues, seen = [], set()
    for path in sorted(BACKLOG.glob("*.md")):
        if path.name.lower() == "readme.md":
            continue
        meta = parse_file(path)
        if meta["id"] in seen:
            raise ValueError(f"duplicate id {meta['id']} in {path.name}")
        seen.add(meta["id"])
        issues.append(meta)
    return issues


def get_token():
    for name in ("GH_TOKEN", "GITHUB_TOKEN"):
        if os.environ.get(name):
            return os.environ[name]
    try:
        return subprocess.run(
            ["gh", "auth", "token"], capture_output=True, text=True, check=True
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return None


def get_repo(arg):
    if arg:
        return arg
    if os.environ.get("GITHUB_REPOSITORY"):
        return os.environ["GITHUB_REPOSITORY"]
    url = subprocess.run(
        ["git", "remote", "get-url", "origin"], capture_output=True, text=True
    ).stdout.strip()
    m = re.search(r"github\.com[:/]([^/]+/[^/.]+)", url)
    if not m:
        sys.exit("Cannot work out the repository; pass --repo owner/name")
    return m.group(1)


def request(method, url, token, payload=None):
    headers = {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "forge-issue-sync",
    }
    if token:
        headers["Authorization"] = f"Bearer {token}"
    data = json.dumps(payload).encode() if payload is not None else None
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req) as resp:
            return json.load(resp)
    except urllib.error.HTTPError as err:
        detail = err.read().decode(errors="replace")[:400]
        raise SystemExit(f"GitHub API {method} {url} failed: {err.code} {detail}")


def fetch_existing(repo, token):
    """All issues (open and closed), pull requests excluded."""
    found, page = [], 1
    while True:
        batch = request(
            "GET", f"{API}/repos/{repo}/issues?state=all&per_page=100&page={page}", token
        )
        found += [i for i in batch if "pull_request" not in i]
        if len(batch) < 100:
            return found
        page += 1


def norm(title):
    return re.sub(r"\s+", " ", title).strip().lower()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--apply", action="store_true", help="create issues (default: dry run)")
    ap.add_argument("--wave", type=int, help="only this wave")
    ap.add_argument("--only", action="append", default=[], help="only this id (repeatable)")
    ap.add_argument("--limit", type=int, help="create at most N issues")
    ap.add_argument("--repo", help="owner/name")
    ap.add_argument("--delay", type=float, default=2.0, help="seconds between creates")
    args = ap.parse_args()

    try:
        issues = load_all()
    except ValueError as err:
        sys.exit(f"Invalid backlog: {err}")

    repo, token = get_repo(args.repo), get_token()
    if args.apply and not token:
        sys.exit("--apply needs GH_TOKEN/GITHUB_TOKEN or a logged-in gh CLI")

    live = fetch_existing(repo, token)
    by_marker, by_title = {}, {}
    for i in live:
        m = MARKER_RE.search(i.get("body") or "")
        if m:
            by_marker[m.group(1)] = i["number"]
        by_title[norm(i["title"])] = i["number"]

    created = skipped = 0
    for it in issues:
        if args.wave is not None and int(it.get("wave", 0) or 0) != args.wave:
            continue
        if args.only and it["id"] not in args.only:
            continue
        label = f"{it['id']} {it['title']}"
        if it.get("existing"):
            print(f"skip  {label}  (mapped to #{it['existing']})")
        elif it.get("hold"):
            print(f"HOLD  {label}  ({it['hold']})")
        elif it["id"] in by_marker:
            print(f"skip  {label}  (already posted as #{by_marker[it['id']]})")
        elif norm(it["title"]) in by_title:
            print(f"skip  {label}  (same title as #{by_title[norm(it['title'])]})")
        elif args.limit is not None and created >= args.limit:
            print(f"later {label}  (limit reached)")
            continue
        elif not args.apply:
            print(f"WOULD CREATE  {label}  labels={it['labels']}")
            created += 1
            continue
        else:
            body = it["body"] + "\n\n" + MARKER.format(it["id"])
            res = request(
                "POST",
                f"{API}/repos/{repo}/issues",
                token,
                {"title": it["title"], "body": body, "labels": it["labels"]},
            )
            print(f"CREATED #{res['number']}  {label}  {res['html_url']}")
            created += 1
            time.sleep(args.delay)
            continue
        skipped += 1

    verb = "created" if args.apply else "would create"
    print(f"\n{verb} {created}, skipped/held {skipped}")


if __name__ == "__main__":
    main()
