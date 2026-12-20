#!/usr/bin/env python3
"""Verify that every public entrypoint in AMMPool is documented in docs/API_REFERENCE.md."""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIB_RS = ROOT / "contracts" / "amm_pool" / "src" / "lib.rs"
API_REFERENCE = ROOT / "docs" / "API_REFERENCE.md"

PUB_FN_RE = re.compile(r"^\s*pub\s+fn\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")


def extract_contract_entrypoints(source: str) -> list[str]:
    """Extract `pub fn` names inside `#[contractimpl] impl ... { ... }` blocks."""
    entrypoints: list[str] = []
    lines = source.splitlines()

    saw_contractimpl = False
    in_impl_block = False
    brace_depth = 0

    for line in lines:
        stripped = line.strip()

        if not in_impl_block:
            if stripped.startswith("#[contractimpl]"):
                saw_contractimpl = True
                continue
            if saw_contractimpl:
                if not stripped or stripped.startswith("//") or stripped.startswith("#["):
                    continue
                if "impl" in stripped and "{" in stripped:
                    in_impl_block = True
                    brace_depth = stripped.count("{") - stripped.count("}")
                    saw_contractimpl = False
                    if brace_depth <= 0:
                        in_impl_block = False
                elif "impl" in stripped:
                    continue
                else:
                    saw_contractimpl = False
            continue

        if brace_depth == 1:
            match = PUB_FN_RE.match(line)
            if match:
                entrypoints.append(match.group(1))

        brace_depth += line.count("{") - line.count("}")
        if brace_depth <= 0:
            in_impl_block = False
            brace_depth = 0

    return entrypoints


def main() -> int:
    if not LIB_RS.is_file():
        print(f"ERROR: contract source not found: {LIB_RS}", file=sys.stderr)
        return 1
    if not API_REFERENCE.is_file():
        print(f"ERROR: API reference not found: {API_REFERENCE}", file=sys.stderr)
        return 1

    entrypoints = extract_contract_entrypoints(LIB_RS.read_text(encoding="utf-8"))
    if not entrypoints:
        print(
            f"ERROR: no #[contractimpl] pub fn entrypoints found in {LIB_RS}",
            file=sys.stderr,
        )
        return 1

    api_doc = API_REFERENCE.read_text(encoding="utf-8")
    missing = [
        name for name in entrypoints if not re.search(rf"\b{re.escape(name)}\b", api_doc)
    ]

    if missing:
        print(
            "ERROR: the following public entrypoints are missing from docs/API_REFERENCE.md:",
            file=sys.stderr,
        )
        for name in missing:
            print(f"  - {name}", file=sys.stderr)
        return 1

    print(
        f"OK: all {len(entrypoints)} public entrypoints are documented in docs/API_REFERENCE.md."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
