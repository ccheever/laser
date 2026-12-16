"""Replay the expanded access capture against the lead's production archive."""
import json
import os
from pathlib import Path
import subprocess

import shutil, re
import owners

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest = target / "access_plus"
dest.mkdir(exist_ok=True)
os.environ["TMPDIR"] = str(dest)
group = target / "vulkan_access"
archive = target / "vulkan_join"
source = (archive / "vulkan.lsrk").read_text()
assert all("// access/" + f + "\n" in source for f in Path("join.txt").read_text().splitlines()+["owner/"+f for f in owners.names()])
assert source.count("pub fn gv_access_retire(") == 1
for sibling in re.findall(r'^from "(.+?\.lsrk)" import',source,re.M):
    shutil.copyfile(archive / sibling, dest / sibling)
laser = os.environ["LASER"]
tests = (group / "tests").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
(dest / "test.lsrk").write_text(source + "\n" + tests)
subprocess.run([laser, "build", dest / "test.lsrk", "--target=wasm32", "--release",
                "--lean", "-o", dest / "test.wasm"], check=True)
passed = int(subprocess.check_output(["node", "../oracle/wasm.cjs", dest / "test.wasm"]))
assert passed == tests.count("pub fn test_") > 0
print("joined wasm32 tests", passed, flush=True)

bridge = dest / "libbridge.rlib"
subprocess.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
                archive / "abi/vulkan.rs", "-L", f"native={archive}", "-lstatic=vulkan", "-o", bridge], check=True)
build = subprocess.check_output([
    "cargo", "rustc", "--offline", "--locked", "--release", "--manifest-path", group / "gpu/Cargo.toml",
    "-p", "exact-gpu-vulkan", "--test", "gv_access", "--message-format=json", "--", "--extern", f"bridge={bridge}"
], text=True)
binary = next(a["executable"] for a in map(json.loads, build.splitlines())
              if a.get("executable") and a["target"]["name"] == "gv_access")
capture = dest / "vectors"
calls = dest / "called"
for path in (capture, calls):
    path.unlink(missing_ok=True)
subprocess.run([binary, "--test-threads=1"], check=True,
               env={**os.environ, "GV_CAPTURE": str(capture), "GV_CALLED": str(calls)})
assert capture.read_bytes() == Path("oracle/expanded-vectors").read_bytes()
assert len(calls.read_text().splitlines()) == len(capture.read_text().splitlines())
print("joined native rows", len(capture.read_text().splitlines()))
