"""Check local Markdown and protocol-schema links in project documentation."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
CHECKED_SUFFIXES = {".md", ".proto"}


def main() -> int:
    errors: list[str] = []
    sources = [ROOT / "README.md", ROOT / "CLAUDE.md"]
    sources.extend((ROOT / "docs").rglob("*.md"))

    for source in sources:
        if not source.is_file():
            continue
        for match in LINK.finditer(source.read_text(encoding="utf-8")):
            target = match.group(1).strip().split(maxsplit=1)[0].strip("<>")
            parsed = urlsplit(target)
            if parsed.scheme or parsed.netloc or not parsed.path:
                continue
            decoded_path = unquote(parsed.path)
            if Path(decoded_path).suffix.lower() not in CHECKED_SUFFIXES:
                continue
            resolved = (source.parent / decoded_path).resolve()
            if not resolved.is_relative_to(ROOT) or not resolved.is_file():
                errors.append(f"{source.relative_to(ROOT)}: missing link target {decoded_path}")

    if errors:
        print("Broken local documentation links:", file=sys.stderr)
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("All local Markdown and protocol-schema links resolve.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
