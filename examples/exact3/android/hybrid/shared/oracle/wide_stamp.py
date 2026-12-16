"""Mutation inputs for segmented effects. Preserve independent receipts."""
import hashlib
import json
import os
from pathlib import Path

kinds = ("chunks", "issue", "dispatch", "outbound", "rollover")


def fingerprint(root, kind):
    files = [
        f"shared/{kind}_api.lsrk",
        f"shared/oracle/{kind}.lsrk",
        "shared/oracle/tests.js",
        "shared/oracle/wide.sh",
        "vendor/base/order.lsrk",
    ]
    if kind == "rollover":
        files.append("shared/active.lsrk")
    return {name: hashlib.sha256((root / name).read_bytes()).hexdigest() for name in files}


def current(root):
    return dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                inputs={kind: fingerprint(root, kind) for kind in kinds})


if __name__ == "__main__":
    print(json.dumps(current(Path.cwd()), indent=2))
