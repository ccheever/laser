import os
import platform
import re
import shutil
import subprocess
from driver import compile_test


def benchmark(g, here):
    ws = g.S / "gpu"
    if ws.exists():
        shutil.rmtree(ws)
    shutil.copytree(g.rust / "gpu", ws, ignore=shutil.ignore_patterns(".git", "target"))
    g.build()
    # Link the original compiler-generated bindings without bypass instrumentation.
    g.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
           g.S/"abi/unit.rs", "-L", f"native={g.S}", "-lstatic=unit", "-o", g.S/"libbridge.rlib"], "bench-bridge")
    with (ws / "vulkan/src/present.rs").open("a") as out:
        out.write((here / "oracle/bench.rs").read_text())
    binary = compile_test(g, "presentation", "bench-build")
    rows = ["pair,arm,calls,checksum,ns,peak_rss_bytes"]
    expected = None
    for i in range(8):
        for arm in (["K", "Rust"] if i % 2 else ["Rust", "K"]):
            with (g.S / "sample").open("w+") as sample:
                proc = subprocess.Popen([binary, "--exact", "present::walk_benchmark", "--nocapture"],
                                        env={**os.environ, "GV_ARM": arm}, stdout=sample)
                _, status, usage = os.wait4(proc.pid, 0)
                proc.returncode = os.waitstatus_to_exitcode(status)
                assert proc.returncode == 0
                sample.seek(0)
                calls, checksum, ns = re.search(r"walk-bench (\d+) (\d+) (\d+)", sample.read()).groups()
                expected = expected or (calls, checksum)
                assert expected == (calls, checksum)
                rss = usage.ru_maxrss * (1 if platform.system() == "Darwin" else 1024)
                if i:
                    rows.append(f"{i},{arm},{calls},{checksum},{ns},{rss}")
    print("\n".join(rows))
