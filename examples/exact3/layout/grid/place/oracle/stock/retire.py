"""Compare the frame release queue before or after the proposed owner change."""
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
    parser.add_argument("--patch", action="store_true", help="apply the proposal in scratch")
    parser.add_argument("--integrate", action="store_true", help="also run grid and block")
    args = parser.parse_args()
    os.environ["CARGO_PROFILE_RELEASE_LTO"] = "thin"
    stage = c.work / "place"
    shutil.copytree(c.root, stage)
    shutil.copyfile(c.root.parent / "shared.lsrk", c.work / "shared.lsrk")
    if args.patch:
        patch = Path("oracle/stock/retirement.patch")
        c.evidence["patch_sha256"] = hashlib.sha256(patch.read_bytes()).hexdigest()
        # The K hunks use exact line numbers. Refuse a different owner before applying.
        original = hashlib.sha256((stage / "owner.lsrk").read_bytes()).hexdigest()
        assert original == "99a7430434742f6a550e6de46002f1d46dfbae3f0b3694a14fa7f7f0daaffefe"
        c.run("git", "apply", "--no-index", "--unidiff-zero", patch, cwd=stage)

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
    extra = ["--cfg", "proposal"] if args.patch else []
    c.run("rustc", stage / "oracle/stock/retire.rs", *flags, *extra, "--extern=gd_place="+str(lib),
          "-o", exe, cwd=c.rust)
    output = c.run(exe)
    print(output, flush=True)
    c.evidence["prefixes"] = output.splitlines()
    if args.integrate:
        # The overlay module resolves its adapter fragments relative to __file__.
        # Load the staged copy so Cargo links exactly the code compared above.
        sys.path.insert(0, str(stage / "oracle"))
        from integrated import integration as integrate
        os.chdir(stage)
        c.evidence["rung3"] = integrate(c.run, c.rust, abi, c.work, ["repeat.rs", "placement.rs"])
        if args.patch:
            overlay = c.work / "overlay/layout/grid/src/placement.rs"
            assert "session.get_mut().retire(0, &mut sizes)" in overlay.read_text()
            report = c.work / "retirement.json"
            report.write_text(json.dumps(c.evidence, indent=2) + "\n")
            print("Retirement evidence", report)


if __name__ == "__main__":
    main()
