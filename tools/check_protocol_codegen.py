"""Verify canonical protobuf Rust generation is repeatable from a clean package build."""

from __future__ import annotations

import hashlib
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GENERATED_RELATIVE_PATH = Path("peerlink.protocol.v1.rs")


def run(*args: str) -> None:
    subprocess.run(args, cwd=ROOT, check=True)


def generated_file() -> Path:
    candidates = list(
        (ROOT / "target" / "debug" / "build" / "peerlink-protocol").glob(
            "*/out/peerlink.protocol.v1.rs"
        )
    )
    candidates = [path for path in candidates if path.is_file()]
    if not candidates:
        raise RuntimeError(f"Cargo did not emit {GENERATED_RELATIVE_PATH}")
    return max(candidates, key=lambda path: path.stat().st_mtime_ns)


def build_and_hash() -> str:
    run("cargo", "clean", "-p", "peerlink-protocol")
    run("cargo", "build", "--locked", "-p", "peerlink-protocol")
    return hashlib.sha256(generated_file().read_bytes()).hexdigest()


def main() -> None:
    first = build_and_hash()
    second = build_and_hash()
    if first != second:
        raise SystemExit(f"protobuf code generation is not reproducible: {first} != {second}")
    print(f"Canonical schema generation is repeatable: {first}")


if __name__ == "__main__":
    main()
