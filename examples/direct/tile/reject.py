"""Reject incorrect or unsupported listings, including a legal but wrong ZIP."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def rejected(laser, graph, reason):
    trial = subprocess.run(
        [laser, "test-region", "tile.lsrk", graph, "--replay", "inputs",
         "--exact-body", "--caller", "transpose", "--json"],
        stdout=subprocess.PIPE, check=False, text=True)
    report = json.loads(trial.stdout)
    if trial.returncode != 1 or report.get("passed") is not False or reason not in report["error"]:
        raise RuntimeError(f"expected {reason!r}: {report}")
    return report["error"]


def main(laser):
    # First two rows are enough to observe a valid but incorrect operation.
    source = Path("packed.lsrm").read_text()
    cases = [
        ("map", "[0 4 1 5]", "[0 4 1 6]", "zip1 requires lane 3 to read index 5"),
        ("alias", "quadrants v4, v5", "quadrants v0, v5", "overlapping writable formal tl"),
        ("nested", "pair_rows bl, br", "pair_rows bl, bl", "overlapping writable formal left"),
        ("wrong", "[0 4 1 5], #0x4e803800", "[2 6 3 7], #0x4e807800", "inputs:2: call 1:"),
    ]
    errors = {}
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        for tag, before, after, reason in cases:
            if source.count(before) != 1:
                raise ValueError(before)
            path = Path(tmp) / f"{tag}.lsrm"
            path.write_text(source.replace(before, after))
            errors[tag] = rejected(laser, path, reason)
        # Check the unsupported listing is legal on this target, without running it.
        body = Path("unsupported.lsrm").read_text().split("  start:", 1)[1]
        subprocess.run(["clang", "-arch", "arm64", "-x", "assembler", "-c",
                        "-o", Path(tmp) / "ld4.o", "-"], input=body, text=True, check=True)
        errors["ld4"] = rejected(laser, "unsupported.lsrm", "unsupported Arm64 instruction ld4")
    print(json.dumps(errors, indent=2))


if __name__ == "__main__":
    main(sys.argv[1])
