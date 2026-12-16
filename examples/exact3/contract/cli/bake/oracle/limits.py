"""Check the real native resource writer on either side of its u32 limit."""
from stage import stage
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
env = os.environ
parent = Path(env["CARGO_TARGET_DIR"]) / "cli-bake"
parent.mkdir(parents=True, exist_ok=True)
source = subprocess.check_output(["python3", "join.py"], cwd=root, text=True)
source += (root / "oracle/limits.lsrk").read_text()
guard = "if as_u64(s.len)+5>4294967295: return -3"
assert source.count(guard) == 1
with tempfile.TemporaryDirectory(dir=parent) as tmp:
    env["TMPDIR"] = tmp
    os.chdir(tmp)
    stage(root,Path.cwd())
    shutil.copyfile(root/"view_index.lsrk",Path.cwd()/"view_index.lsrk")
    shutil.copyfile(root/"vendor/base/text.lsrk", "text.lsrk")
    results = {}
    count = "let n=(s.len-12)/40"
    assert source.count(count)==1
    for mode, code in [("control", source), ("fault", source.replace(guard, "if false: return -3")),
                       ("ancestor_fault",source.replace(count,"let n=(s.len+12)/40"))]:
        Path("bake.lsrk").write_text(code)
        subprocess.run([env["LASER"], "build", "bake.lsrk", "--release", "--lean",
                        "--static-lib", "libbake.a", "--emit-abi", "abi"],
                       stdout=sys.stderr, check=True)
        subprocess.run(["cc", "-O2", "-Iabi", root/"oracle/limits.c", "libbake.a",
                        "-lm", "-o", "limits"], check=True)
        text = subprocess.check_output(["./limits"] + (["ancestor"] if mode=="ancestor_fault" else []), text=True)
        results[mode] = [list(map(int, row.split())) for row in text.splitlines()]
    ancestor=results["control"].pop(0)
    assert ancestor == [4294967292,0,-1] and results["fault"].pop(0)==ancestor
    assert results["ancestor_fault"] != [ancestor], results
    results["ancestor_control"]=[ancestor]
    assert results["control"] == [[4294967290, 0, -1], [4294967291, 0, -3]], results
    assert results["fault"][0] == results["control"][0], results
    assert results["fault"][1] != results["control"][1], results
    pin = env.get("K_PIN") or env.get("LASER_PIN") or subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=Path(env["LASER"]).resolve().parent, text=True).strip()
    print(json.dumps(dict(compiler_pin=pin, finish_checks_per_build=3,
                          columns=["input_bytes", "status", "return_when_status_zero"],
                          **results), indent=2))
