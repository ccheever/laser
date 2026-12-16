"""Interrupt one generated FFI entry at a time in a separate probe build.

If an adapter starts doing a job itself, that interruption no longer
reaches the client. Never modify the bindings used by the normal suites.
"""
from pathlib import Path
import json
import os
import re
import subprocess

here = Path(__file__).resolve().parent
out = Path("skip")
out.mkdir()
source = Path("kapi/api.rs").read_text()
# List the expected runtime calls independently of the adapter text. The
# five special entries below belong only to Rust's deliberate test faults.
test_only = {"gh_age", "gh_offset", "gh_take", "gh_pixels_biased", "gh_write_bounded"}
internal = {"gh_changed", "gh_field_key", "gh_audio_limits"}
names = set(re.findall(r"^pub fn (gh_\w+)\(", source, re.M)) - test_only - internal
assert names
for name in sorted(names):
    pattern = rf"^pub fn {name}\([^\n]*\{{\n"
    guard = f'if std::env::var("GH_SKIP").as_deref()==Ok("{name}") {{ return Err(LaserError::Fail(271828)); }}\n'
    source, n = re.subn(pattern, lambda m: m[0] + guard, source, flags=re.M)
    assert n == 1, name
(out/"ffi.rs").write_text(source)
gpu, = [p for line in Path("integrated-artifacts.jsonl").read_text().splitlines()
        for item in [json.loads(line)] if item["reason"] == "compiler-artifact"
        and item["target"]["name"] == "exact_gpu_device"
        for p in item["filenames"] if p.endswith(".rlib")]
cmd = ["rustc", "--edition=2021", "-L", "native=.", "-L", "dependency=skip",
       "-L", "dependency=" + str(Path(gpu).parent)]
subprocess.run(cmd + ["--crate-type=rlib", "--crate-name=laser_host_binding",
                       str(out/"ffi.rs"), "--out-dir", str(out)], check=True)
deps = ["--extern", "exact_gpu_device="+gpu]
subprocess.run(cmd + deps + ["--crate-type=rlib", "--crate-name=exact_game_host",
    "integrated/host/src/lib.rs", "--extern", "laser_host_binding=skip/liblaser_host_binding.rlib",
    "--out-dir", str(out)], check=True)
subprocess.run(cmd + deps + ["--test", str(here/"probes.rs"),
    "--extern", "exact_game_host=skip/libexact_game_host.rlib", "-lstatic=api", "-o", "skip/run"], check=True)
subprocess.run(["skip/run"], stdout=subprocess.DEVNULL, check=True)
for name in sorted(names):
    p = subprocess.run(["skip/run", "--test-threads=1"], env=dict(os.environ, GH_SKIP=name),
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    assert p.returncode == 101 and "Fail(271828)" in p.stdout, (name, p.stdout)
    print("refused skip", name)
