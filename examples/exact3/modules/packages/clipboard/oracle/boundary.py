"""Run the Rust oracle driver a second time over the installed K adapter."""
from probe import audit
from public import compare
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "clipboard_audit"
tree = work / "exact"
crate = tree / "modules/packages/clipboard"
env = dict(os.environ, TMPDIR=str(work))
report = work / "evidence.json"
evidence = json.loads((work / "pending.json").read_text())
stage = evidence["rung3"]
assert (crate / "src/kernel.rs").read_bytes() == (work / "clipboard.rs").read_bytes()
assert evidence["rung1"]["source_sha256"] == hashlib.sha256((work / "clipboard.lsrk").read_bytes()).hexdigest()

def cargo(action, *args):
    cmd = ["cargo", action, "--offline", "--locked", "-p", "exact-pkg-clipboard", *args]
    stage["commands"].append(" ".join(cmd))
    result = subprocess.run(cmd, cwd=tree, env=env, text=True, stdout=subprocess.PIPE)
    if result.returncode:
        raise SystemExit(result.stdout)
    return result.stdout

# Do not leave the two helper modules in Cargo's automatic example set.
examples = crate / "examples"
examples.mkdir()
try:
    for name in ("vectors.rs", "host.rs"):
        shutil.copyfile(Path("oracle") / name, examples / name)
    actual = cargo("run", "-q", "--example", "vectors")
    assert actual == Path("oracle/vectors.jsonl").read_text()
    stage["adapter_vectors"] = len(actual.splitlines())
    print(stage["adapter_vectors"], "adapter rows match stock Rust byte for byte", flush=True)
finally:
    shutil.rmtree(examples)

log = cargo("test", "--lib", "--features", "jni", "--", "--test-threads=1")
cases = sorted(re.findall(r"^test (.+?) \.\.\. ok$", log, re.M))
assert cases == stage["cases"]
stage["jni_feature_host_tests"] = len(cases)
print(len(cases), "package tests passed with the JNI feature enabled", flush=True)
audit(crate,tree,work,env,stage)
compare(crate, tree, work, env, stage)
assert all(stage["byte_c_and_vm_dispatch"][key] == evidence["rung2"]["generated"][key]
           for key in ("html", "png", "invalid_utf8", "seed"))
report.write_text(json.dumps(evidence, indent=2) + "\n")
