# Copyright 2026 Ryan Duguid. SPDX-License-Identifier: Apache-2.0
"""Thin compatibility shim delegating Skills CLI discovery to accounting-skills."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[1]
MANIFEST = REPOSITORY / "tools" / "accounting-skills" / "Cargo.toml"
BINARY_NAME = "accounting-skills.exe" if os.name == "nt" else "accounting-skills"
RELEASE_BINARY = REPOSITORY / "tools" / "accounting-skills" / "target" / "release" / BINARY_NAME


def main() -> int:
    if RELEASE_BINARY.is_file():
        command = [str(RELEASE_BINARY), "verify-skills-cli", "--root", str(REPOSITORY)]
    else:
        command = [
            "cargo",
            "run",
            "--locked",
            "--quiet",
            "--manifest-path",
            str(MANIFEST),
            "--",
            "verify-skills-cli",
            "--root",
            str(REPOSITORY),
        ]
    return subprocess.run(command, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
