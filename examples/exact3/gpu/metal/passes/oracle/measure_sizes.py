"""Compare the pinned stage decisions with the joined Metal archive."""
import os
from pathlib import Path
import subprocess
import sys

from sizes import prepare

group = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(group.parent / "archive/oracle"))
from measure import samples

os.chdir(group)
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_reports"
trial = work / "pass-bench"
trial.mkdir(exist_ok=True)
driver = work / "pass_bench.rs"
exe = trial / "bench"
driver.write_text(prepare(work) + Path("oracle/bench_sizes.rs").read_text())
subprocess.run(["rustc", "--edition=2024", "-O", "-Awarnings", driver, "-L", work,
                "-lstatic=gm_joined", "-o", exe], check=True)
labels = ["Rust-A", "Rust-B"] if sys.argv[1:] == ["noise"] else ["Rust", "K"]
samples(trial, exe, ["visits", "uploads", "checksum"], labels)
