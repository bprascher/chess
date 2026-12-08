#!/usr/bin/env python3
"""CR-60 local Markdown link audit for requirements artifacts (stdlib only)."""
from __future__ import annotations
import re
import sys
import unicodedata
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EXCLUDED = {".git", "target", "node_modules", "vendor"}
TARGETS = {ROOT / "docs/requirements.md", ROOT / "docs/requirements-changelog.md"}


def github_slug(text: str) -> str:
    text = re.sub(r"<[^>]*>", "", text).replace("`", "").replace("*", "").replace("_", "")
    text = unicodedata.normalize("NFC", text.lower())
    text = re.sub(r"[^\w -]", "", text)
    return text.replace(" ", "-")


def targets_in(path: Path):
    text = path.read_text(errors="replace")
    urls = re.findall(r"\]\(\s*<?([^\s)>]+)", text)
    urls += re.findall(r"^\s*\[[^\]]+\]:\s*<?([^\s>]+)", text, re.M)
    for url in urls:
        if url.startswith(("http://", "https://", "mailto:", "data:")):
            continue
        url = urllib.parse.unquote(url)
        pathpart, _, fragment = url.partition("#")
        resolved = (path.parent / pathpart).resolve() if pathpart else path.resolve()
        if resolved in TARGETS:
            yield url, resolved, fragment


def main() -> int:
    markdown = [p for p in ROOT.rglob("*.md") if not (EXCLUDED & set(p.relative_to(ROOT).parts))]
    target_text = {p: p.read_text(errors="replace") for p in TARGETS}
    target_anchors = {
        p: {github_slug(h) for h in re.findall(r"^#{1,6}\s+(.+)$", text, re.M)}
        | set(re.findall(r"<a\s+(?:id|name)=[\"']([^\"']+)", text, re.I))
        for p, text in target_text.items()
    }
    refs = []
    for source in markdown:
        for url, target, fragment in targets_in(source):
            refs.append((source, url, target, fragment))
    bad = []
    for source, url, target, fragment in refs:
        if not fragment:
            continue
        if re.fullmatch(r"L\d+", fragment):
            valid = int(fragment[1:]) <= len(target_text[target].splitlines())
        else:
            valid = fragment in target_anchors[target]
        if not valid:
            bad.append((source.relative_to(ROOT).as_posix(), url))
    print(f"Scanner: audit-requirements-links.py v1; Python {sys.version.split()[0]}; stdlib only")
    print("Scope: all repository Markdown except .git, target, node_modules, vendor")
    print(f"Markdown files scanned: {len(markdown)}")
    print(f"Parsed local Markdown links/reference definitions to requirements artifacts: {len(refs)}")
    for source_name, target_name in (("requirements.md", "requirements-changelog.md"), ("requirements-changelog.md", "requirements.md")):
        source_path = ROOT / "docs" / source_name
        target_path = ROOT / "docs" / target_name
        directional = [r for r in refs if r[0].resolve() == source_path and r[2] == target_path]
        directional_bad = [b for b in bad if b[0] == source_path.relative_to(ROOT).as_posix() and target_name in b[1]]
        print(f"{source_name} -> {target_name}: {len(directional)} refs, {len(directional_bad)} unresolved")
    print(f"Unresolved target anchors: {len(bad)}")
    for source, url in bad:
        print(f"UNRESOLVED {source}: {url}")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
