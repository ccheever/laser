"""Match the stock methods against the native K owner."""
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile

from source import implementation
import sys
sys.path.insert(0, str(Path("../oracle").resolve()))
from pins import pins
from schema import imported_owner

rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
src = rust / "engine/core-plan/src"
target = Path(os.environ["CARGO_TARGET_DIR"])
target.mkdir(parents=True, exist_ok=True)


def method(path, name):
    text = (src / path).read_text()
    start = text.index("    pub fn " + name + "(")
    return text[start:text.index("\n    }", start)+6]


def sample(arm):
    cmd = [work / "bench", arm]
    measure = platform.system() == "Linux" and Path("/usr/bin/time").exists()
    if measure:
        cmd = ["/usr/bin/time", "-o", work / "rss", "-f", "%M", *cmd]
    ns, checksum = map(int, subprocess.check_output(cmd, text=True).split())
    return dict(ns=ns, checksum=checksum, peak_kib=int((work / "rss").read_text()) if measure else None)


with tempfile.TemporaryDirectory(dir=target) as directory:
    work = Path(directory)
    names = [("state/hooks.rs","open_modal"), ("state.rs","close_modal"), ("state.rs","open_modals")]
    methods = "\n".join(method(*spec) for spec in names)
    (work / "methods.rs").write_text("impl Session {\n" + methods + "\n}\n")
    (work / "types.lsrk").write_bytes(Path("../types.lsrk").read_bytes())
    (work / "session.lsrk").write_text(imported_owner(implementation(), Path("../types.lsrk")) + Path("owner.lsrk").read_text())
    abi = work / "abi"
    subprocess.run([laser, "build", work / "session.lsrk", "--release", "--lean", "--owner", "CpSession",
                    "--emit-abi", abi, "--static-lib", abi / "libsession.a"], check=True)
    (work / "session.rs").write_bytes((abi / "session.rs").read_bytes())
    subprocess.run(["rustc", "--edition=2024", "-Copt-level=3", Path("oracle/bench.rs").resolve(),
                    "-L", abi, "-lstatic=session", "-o", work / "bench"], cwd=rust,
                   env={**os.environ, "OUT_DIR": str(work)}, check=True)
    pairs = []
    for i in range(10):
        order = ("rust", "k") if i%2 == 0 else ("k", "rust")
        pair = {arm: sample(arm) for arm in order}
        if pair["rust"]["checksum"] != pair["k"]["checksum"]:
            raise ValueError(pair)
        if i:
            pairs.append(pair)
            print(i, pair, flush=True)
    ratios = [p["k"]["ns"]/p["rust"]["ns"] for p in pairs]
    result = dict(**pins(rust, laser), workload="modal", calls=100000, keys=53, pairs=pairs,
                  median_ratio=statistics.median(ratios), quartiles=statistics.quantiles(ratios))
    Path("baseline.json").write_text(json.dumps(result, indent=2)+"\n")
    print("Median K/Rust", result["median_ratio"])
