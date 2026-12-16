import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "../oracle")
sys.argv[1:] = []
import group

s = group.S
group.build()
# The testing bridge checks a bypass environment variable on every call.
# Keep that instrumentation outside either timed loop.
group.run(["rustc", "-O", "--edition=2024", "--crate-name", "bridge", "--crate-type=rlib",
           s / "abi/unit.rs", "-L", f"native={s}", "-lstatic=unit",
           "-o", s / "libbench.rlib"], "bench-bridge")
gpu = s / "benchmark/gpu"
if gpu.exists():
    shutil.rmtree(gpu)
shutil.copytree(group.rust / "gpu", gpu, ignore=shutil.ignore_patterns("target", ".git"))
examples = gpu / "vulkan/examples"
shutil.copyfile("oracle/bench.rs", examples / "processor_baseline.rs")
shutil.copyfile(gpu / "vulkan/tests/support/processor.rs", examples / "processor.rs.inc")
out = group.run(["cargo", "rustc", "--release", "--offline", "--locked",
                 "--manifest-path", gpu / "Cargo.toml", "-p", "exact-gpu-vulkan",
                 "--example", "processor_baseline", "--message-format=json", "--",
                 "--extern", f"bridge={s}/libbench.rlib"], "bench-build")
binary, = [a["executable"] for a in map(json.loads, out.splitlines()) if a.get("executable")]
subprocess.run([binary], check=True)

# Capture each executable separately. The Mach and Linux kernels
# report peak RSS in bytes and KiB respectively.
for engine in ["rust", "k"]:
    child = os.posix_spawn(binary, [binary, engine], os.environ)
    _, status, usage = os.wait4(child, 0)
    assert status == 0
    unit = 1 if sys.platform == "darwin" else 1024
    print(f"{engine},peak process RSS bytes,{usage.ru_maxrss * unit}")
