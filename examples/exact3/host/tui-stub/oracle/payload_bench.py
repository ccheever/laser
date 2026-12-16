"""Measure both sides of the production IPC payload adapter without call tracing."""
import os
from pathlib import Path
import platform
from runpy import run_path
import shutil
import subprocess

from integrate import replace_between

tmp = Path(os.environ["TMPDIR"]) / "payload-bench"
src = tmp / "src"
original = Path(os.environ["RUST_TREE"]) / "host/tui-stub/src"
(tmp / "examples").mkdir(parents=True, exist_ok=True)
(src / "bin").mkdir(parents=True, exist_ok=True)
for path in ("lib.rs", "ipc.rs", "supervisor.rs", "bin/exact_tui_build.rs"):
    shutil.copyfile(original / path, src / path)
(tmp / "examples/helper_probe.rs").write_text("")
run_path("build/oracle/adapter/install.py")["install"](src, replace_between)
for name in ("shared/text.lsrk", "shared/artifact.lsrk", "build/payload.lsrk", "build/oracle/bench.rs"):
    shutil.copy(name, tmp)
subprocess.run([os.environ["LASER"], "build", "payload.lsrk", "--release", "--lean",
                "--emit-abi", ".", "--static-lib", "libpayload.a"], cwd=tmp, check=True)
subprocess.run(["rustc", "--edition=2024", "-Copt-level=3", "bench.rs", "-L", ".", "-lstatic=payload"],
               cwd=tmp, check=True)
exe = tmp / "bench"
records = ["bytes,calls,sample,arm,elapsed_ns,max_rss_bytes,checksum"]
for size, count in ((64, 100000), (4096, 8192), (65536, 512)):
    args = [str(size), str(count)]
    subprocess.run([exe, "verify", *args], check=True)
    checksum = None
    for i in range(9):
        arms = ["rust", "control", "k"]
        for arm in arms[i % 3:] + arms[:i % 3]:
            child = subprocess.Popen([exe, arm, *args], stdout=subprocess.PIPE, text=True)
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert not child.returncode
            ns, value = map(int, child.stdout.read().split())
            if checksum is None:
                checksum = value
            assert value == checksum
            rss = usage.ru_maxrss * (1024 if platform.system() == "Linux" else 1)
            records.append(f"{size},{count},{i},{arm},{ns},{rss},{value}")
            print(records[-1], flush=True)
Path("build/bench.csv").write_text("\n".join(records) + "\n")
