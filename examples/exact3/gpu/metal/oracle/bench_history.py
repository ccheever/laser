"""Run after ./check.sh build on Darwin. Print paired timings and peak RSS as CSV."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path("shared").resolve()))
import history


def run(args, _log):
    return subprocess.check_output(args, text=True)


def measure(root):
    work = root / "bench-history"
    work.mkdir(exist_ok=True)
    os.environ["TMPDIR"] = str(work)
    assert history.observe(work, run) == history.vectors.read_text()
    model = (work / "history.rs").read_text()
    header, stock = model.split("fn record(", 1)
    source = header[:header.rindex("}")] + Path("shared/adapter/history.rs").read_text()
    source += '\nmod gm_history { include!("gm_history.rs"); }\n'
    source += Path("oracle/bench_history.rs").read_text()
    source += "}\nfn record(" + stock[:stock.index("fn main()")]
    source += 'fn main() { pacing::measure(std::env::args().nth(1).unwrap() == "k"); }\n'
    shutil.copyfile(root / "abi/gm_history.rs", work / "gm_history.rs")
    (work / "measure.rs").write_text(source)
    exe = work / "measure"
    subprocess.run(["rustc", "--edition=2024", "-Awarnings", "-O", work / "measure.rs",
                    "-L", root, "-lstatic=gm_joined", "-o", exe], check=True)

    expected = None
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["pair", "language", "elapsed_ns", "checksum", "peak_rss_bytes"])
    for pair in range(10):
        order = ["rust", "k"] if pair % 2 else ["k", "rust"]
        for label in order + ["repeat"]:
            with (work / "sample").open("w+") as sample:
                proc = subprocess.Popen([exe, "rust" if label == "repeat" else label], stdout=sample)
                _, code, usage = os.wait4(proc.pid, 0)
                proc.returncode = os.waitstatus_to_exitcode(code)
                assert proc.returncode == 0
                sample.seek(0)
                elapsed, checksum = map(int, sample.read().split())
            if expected is None:
                expected = checksum
            assert checksum == expected
            if pair:
                writer.writerow([pair, label, elapsed, checksum, usage.ru_maxrss])


if __name__ == "__main__":
    if sys.platform != "darwin":
        sys.exit("The RSS column uses Darwin wait4 units.")
    measure(Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_reports")
