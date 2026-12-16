"""Run the pinned registration suite in two optimized executables on macOS."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

root = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(root / "oracle"))
import integration


def build(tree, label):
    args = ["cargo", "test", "--offline", "--locked", "--release", "--no-run",
            "--manifest-path", tree / "Cargo.toml", "-p", "exact-gpu-metal",
            "--test", "registration", "--message-format=json-render-diagnostics"]
    output = subprocess.check_output(args, text=True)
    files = [event["executable"] for event in map(json.loads, output.splitlines())
             if event.get("executable") and event["target"]["name"] == "registration"]
    (path,) = files
    return shutil.copy2(path, tree.parent / label)


def sample(exe, log):
    with log.open("w+") as stream:
        start = time.perf_counter_ns()
        child = subprocess.Popen([exe, "--test-threads=1"], stdout=stream, stderr=subprocess.STDOUT)
        _, status, usage = os.wait4(child.pid, 0)
        elapsed = time.perf_counter_ns() - start
        child.returncode = os.waitstatus_to_exitcode(status)
        stream.seek(0)
        text = stream.read()
        if child.returncode or "test result: ok. 5 passed; 0 failed; 0 ignored" not in text:
            sys.exit(text)
    return elapsed, usage.ru_maxrss


def measure():
    os.chdir(root)
    if sys.platform != "darwin":
        sys.exit("requires Apple Metal")
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_reports"
    if not (work / "libgm_joined.a").is_file():
        sys.exit("run ./check.sh build first")
    trial = Path(tempfile.mkdtemp(prefix="registration-", dir=work))
    os.environ.update(GM_WORK=str(work), CARGO_TARGET_DIR=str(trial / "target"), TMPDIR=str(trial))
    src = Path(os.environ["RUST_TREE"]).resolve() / "gpu"
    tree = shutil.copytree(src, trial / "gpu", ignore=shutil.ignore_patterns("target", ".git"))
    stock = build(tree, "stock")
    integration.overlay(tree, ["joined"])
    test = Path("metal/tests/registration.rs")
    assert (tree / test).read_bytes() == (src / test).read_bytes()
    joined = build(tree, "joined")
    assert stock.read_bytes() != joined.read_bytes()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["pair", "language", "tests", "elapsed_ns", "peak_rss_bytes"])
    for labels in (["Rust", "Joined"], ["Rust-A", "Rust-B"]):
        for pair in range(8):
            for label in (labels if pair % 2 == 0 else labels[::-1]):
                exe = joined if label == "Joined" else stock
                ns, rss = sample(exe, trial / f"{label}-{pair}.log")
                if pair:
                    writer.writerow([pair, label, 5, ns, rss])


if __name__ == "__main__":
    measure()
