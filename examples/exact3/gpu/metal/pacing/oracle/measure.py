"""Run after pacing/check.sh with its CARGO_TARGET_DIR. Output paired samples."""
import csv
import os
from pathlib import Path
import platform
import subprocess
import sys

import spec


def measure(work):
    fixture = (work / "reference.rs").read_text()
    body = Path(__file__).with_name("measure.rs").read_text()
    entry = fixture[:fixture.index("    pub fn run() {")] + body + "}\nfn main(){oracle::measure()}\n"
    mixed = spec.source(work / "trial/metal")
    (work / "measured.rs").write_text(mixed.replace('concat!(env!("GM_WORK"), "/abi/', 'concat!("abi/'))
    for name in ("Rust", "K"):
        src = work / f"time_{name}.rs"
        src.write_text(entry if name == "Rust" else entry.replace('include!("original.rs")', 'include!("measured.rs")'))
        cmd = ["rustc", "--edition=2024", "-O", "-Awarnings", *spec.flags, src, "-o", work / name]
        if name == "K":
            cmd += ["-L", work, "-lstatic=candidate"]
        subprocess.run(cmd, check=True)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["pair", "language", "updates", "serial_sum", "elapsed_ns", "peak_rss_bytes"])
    expected = None
    for pair in range(8):
        for name in (["Rust", "K"] if pair % 2 == 0 else ["K", "Rust"]):
            with (work / "time.log").open("w+") as sample:
                p = subprocess.Popen([work / name], stdout=sample)
                _, status, usage = os.wait4(p.pid, 0)
                p.returncode = os.waitstatus_to_exitcode(status)
                if p.returncode:
                    raise SystemExit(p.returncode)
                sample.seek(0)
                n, total, ns = sample.read().split()
            if expected is None:
                expected = (n, total)
            assert (n, total) == expected
            rss = usage.ru_maxrss * (1 if platform.system() == "Darwin" else 1024)
            if pair:
                writer.writerow([pair, name, n, total, ns, rss])


if __name__ == "__main__":
    measure(Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_pacing")
