"""Time the pinned lookup and the joined adapter after ./check.sh build."""
import os
from pathlib import Path
import subprocess
import sys

from variants import reference

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "archive/oracle"))
from measure import samples


def measure(noise):
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_reports"
    trial = work / "variant-bench"
    trial.mkdir(exist_ok=True)
    driver = trial / "bench.rs"
    template = (here / "variant_bench.rs").read_text()
    adapter = (here / "adapter/variant.rs").read_text()
    driver.write_text(template.replace("// REFERENCE", reference()).replace("// ADAPTER", adapter))
    exe = trial / "bench"
    subprocess.run(["rustc", "--edition=2024", "-O", "-Awarnings", driver,
                    "-L", work, "-lstatic=gm_joined", "-o", exe],
                   env=dict(os.environ, GM_WORK=str(work)), check=True)
    labels = ["Rust-A", "Rust-B"] if noise else ["Rust", "K"]
    samples(trial, exe, ["queries", "rows", "checksum"], labels)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["noise"]):
        sys.exit("expected no argument or noise")
    measure(bool(sys.argv[1:]))
