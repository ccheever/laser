"""Compare the frame release queue at every sparse and dense prefix."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys

sys.path.insert(0, "oracle")
import check as c


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--integrate", action="store_true", help="also run grid and block")
    parser.add_argument("--output", type=Path, default=c.work / "retirement.json")
    args = parser.parse_args()
    report = args.output.resolve()
    os.environ["CARGO_PROFILE_RELEASE_LTO"] = "thin"
    stage = c.work / "place"
    shutil.copytree(c.root, stage)
    shutil.copyfile(c.root.parent / "shared.lsrk", c.work / "shared.lsrk")
    shutil.copytree(c.root.parent / "shared", c.work / "shared")
    c.evidence["owner_sha256"] = hashlib.sha256((stage / "owner.lsrk").read_bytes()).hexdigest()

    abi = c.work / "abi"
    abi.mkdir()
    os.environ["GRID_STAGE"] = str(abi)
    output = c.run("./check.sh", "owner", cwd=stage)
    c.evidence["owner_cycles"] = int(output.split("Placement owner sequences ")[1])
    flags = c.harness()
    src = abi / "lib.rs"
    lib = abi / "libgd_place.rlib"
    src.write_text((abi / "place.rs").read_text() + "\npub mod cells;\n")
    c.run("rustc", "--edition=2021", "-O", "-Cpanic=abort", "--crate-name=gd_place",
          "--crate-type=rlib", src, "-Lnative="+str(abi), "-lstatic=place",
          "-lstatic=cells", "-o", lib, cwd=c.rust)
    exe = c.work / "retire"
    c.run("rustc", stage / "oracle/stock/retire.rs", *flags, "--extern=gd_place="+str(lib),
          "-o", exe, cwd=c.rust)
    output = c.run(exe)
    print(output, flush=True)
    rows = output.splitlines()
    assert all("mismatches=0" in row for row in rows)
    # The grid audit consumes the original sparse/dense pair separately.
    c.evidence["prefixes"] = [row for row in rows if ", prefixes=" in row and "column=" not in row]
    c.evidence["additional_prefixes"] = [row for row in rows if "column=" in row]
    assert len(c.evidence["prefixes"]) == 2 and c.evidence["additional_prefixes"]
    counts = [int(row.split("prefixes=")[1].split(",")[0]) for row in rows[:-1]]
    assert rows[-1] == f"total={sum(counts)}, mismatches=0"
    c.evidence["total_prefixes"] = sum(counts)
    if args.integrate:
        # The overlay module resolves its adapter fragments relative to __file__.
        # Load the staged copy so Cargo links exactly the code compared above.
        sys.path.insert(0, str(stage / "oracle"))
        from integrated import integration as integrate
        os.chdir(stage)
        c.evidence["rung3"] = integrate(c.run, c.rust, abi, c.work, ["repeat.rs", "placement.rs"])
        overlay = c.work / "overlay/layout/grid/src/placement.rs"
        assert "session.get_mut().retire(0, &mut sizes)" in overlay.read_text()
    report.write_text(json.dumps(c.evidence, indent=2) + "\n")
    print("Retirement evidence", report)


if __name__ == "__main__":
    main()
