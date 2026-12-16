"""Build the A prefix of the shared join and compare it with Exact3."""
import csv
import gzip
import hashlib
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys
from inputs import prepare_vectors, host_vectors, check_vector_lengths

env = os.environ.copy()
laser = env["LASER"]
d = Path(env["TMPDIR"]).resolve()
target = Path(env["CARGO_TARGET_DIR"]).resolve()
rust = Path(env["RUST_TREE"]).resolve()
web = rust / "store/web"
shared = Path("../oracle").resolve()
harness = d / "harness"
vendor = ["vendor/api/" + n for n in ("utf8", "bytes", "api", "batch")]
vendor += ["vendor/files/utf8", "vendor/files/files", "types"]
files = "crc eight format header manifest layout slot heads work".split()
prefix = "\n".join(Path("..", s + ".lsrk").read_text() for s in vendor) + "\n"
if sys.argv[1:] == ["prefix"]:
    (d/"prefix.txt").write_text(prefix)
    sys.exit(0)
raw = "\n".join(Path(s + ".lsrk").read_text() for s in files)
src = d / "web.lsrk"
src.write_text(prefix + raw)
proof = dict(group="A", compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"],
             host=platform.platform(), python=platform.python_version(), join_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
             k_files=["A/"+f+".lsrk" for f in files], needs=[])
assert proof["rust_pin"] == "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
for section in ("rung1", "rung2", "wasm32", "rung3"):
    proof[section] = dict(commands=[])


def run(section, *args, cwd=None, fail=False, extra=None):
    cmd = shlex.join(list(map(str, args)))
    for path, key in [(laser,"LASER"), (d,"TMPDIR"), (target,"CARGO_TARGET_DIR"), (rust,"RUST_TREE")]:
        cmd = cmd.replace(str(path), "$" + key)
    if extra:
        cmd = " ".join(f"{key}={shlex.quote(value)}" for key,value in extra.items())+" "+cmd
    proof[section]["commands"].append(cmd)
    p = sp.run(args, cwd=cwd, env={**env, **(extra or {})}, text=True, capture_output=True)
    if fail and not p.returncode:
        raise RuntimeError("negative control survived: "+cmd)
    if p.returncode and not fail:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def prepare():
    harness.mkdir(exist_ok=True)
    shutil.copy(shared / "Cargo.lock", harness)
    manifest = (shared / "Cargo.toml").read_text().replace("../../../../../../rust/store", (rust/"store").as_posix())
    (harness/"Cargo.toml").write_text(manifest.split("[lib]")[0])
    inputs = (web/"src/native/crc_tests.rs").read_text()
    (d/"input.rs").write_text(inputs[inputs.index("fn random("):].split("\n}",1)[0]+"\n}\n")
    env.update(SW_INPUT=str(d/"input.rs"), SW_BINDINGS=str(d/"web.rs"))
    shutil.copy(shared/"bench.rs", harness)
    prepare_vectors(harness, web, shared, env)


def replay(vectors):
    tests = d/"replay.lsrk"
    tests.write_text(src.read_text()+"\n"+vectors)
    count = vectors.count("pub fn test_sw_")
    result = json.loads(run("rung2", laser, "test", tests, "--json"))
    assert result["ok"] and result["passed"] == count > 0
    assert result["entry_errors"]==0 and len(result["entries"])==1
    entry=result["entries"][0]
    assert entry["status"]=="complete" and Path(entry["path"]).resolve()==tests.resolve()
    assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    proof["rung2"].update(tests=count, arms=result["arms"],
        vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
    print("Three arms", count, flush=True)
    for t, section in [("native64","rung1"), ("wasm32","wasm32")]:
        v = json.loads(run(section, laser, "verify", src, "--lean", "--target="+t, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        proof[section].update(approved=n, residual=v["lean_total_sites"]-n)
        print(t, n, "of", v["lean_total_sites"], flush=True)
    run("wasm32",laser,"build",tests,"--target=wasm32","--release","--lean",
        "--wasm-ld-arg","-zstack-size=1048576","-o",d/"web.wasm")
    passed = int(run("wasm32","node","../oracle/wasm.js",d/"web.wasm"))
    assert passed == count
    proof["wasm32"]["passed"] = passed


cargo = ["--offline","--locked","--release","--manifest-path",harness/"Cargo.toml"]
prepare()
proof["rustc"] = run("rung2","rustc","--version").strip()
assert proof["rustc"].startswith("rustc 1.100.1 ")
proof["laser"] = run("rung1",laser,"--version").strip()
assert "git="+proof["compiler_pin"] in proof["laser"]
proof["rows"] = list(csv.DictReader(Path("coverage.csv").read_text().splitlines()))
assert len(proof["rows"])==6
for row in proof["rows"]:
    path = rust/row["rust_path"]
    assert len(path.read_bytes().split(b"\n"))==int(row["rust_lines"])
    assert all(Path(path).stem in files for path in row["k_paths"].split())
    row["physical_lines"]=len(path.read_bytes().splitlines())
assert sum(r["physical_lines"] for r in proof["rows"])==1520


def build():
    run("rung1",laser,"build",src,"--target=native64","--release","--lean",
        "--emit-abi",d,"--static-lib",d/"libweb.a")


def generate(count=1_000_000, alternate=None):
    run("rung2","cargo","rustc",*cargo,"--features","observe","--bin","web-generate","--","-Lnative="+str(d),"-lstatic=web")
    def trial(*args):
        seed,n = map(int, run("rung2",target/"release/web-generate",str(count),*args).split())
        assert n == count
        print("Generated", seed, n, flush=True)
        return dict(seed=seed,trials=n)
    first = trial()
    proof["rung2"]["generated"] = first
    if alternate is not None:
        assert 0 < alternate < 2**64 and alternate != first["seed"]
        second = trial(str(alternate))
        assert second["seed"] == alternate
        proof["rung2"]["alternate_generated"] = second


if sys.argv[1:2] == ["generate"]:
    assert len(sys.argv)<=3
    build()
    generate(alternate=int(sys.argv[2],0) if len(sys.argv)==3 else None)
    sys.exit(0)
if sys.argv[1:] == ["bench"]:
    build()
    run("rung1","cargo","rustc",*cargo,"--bin","web-bench","--","-Lnative="+str(d),"-lstatic=web")
    print(run("rung1", "python3", "-c",
        "import resource,subprocess,sys; subprocess.run(sys.argv[1:], check=True); "
        "print('combined_maxrss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))",
        target/"release/web-bench"),end="")
    sys.exit(0)
run("rung2","cargo","build",*cargo,"--features","observe","--bin","web-vectors")
vectors = run("rung2",target/"release/web-vectors")
vectors += Path("oracle/loans.lsrk").read_text()
(d/"vectors.lsrk").write_text(vectors)
if sys.argv[1:] == ["record"]:
    Path("oracle/vectors.gz").write_bytes(gzip.compress(vectors.encode(),mtime=0))
    sys.exit(0)
from mutations import check
from integrate import integrate

has_crc = "sw_a_form(op: 1, available: true, testing: false, size: 0)!=2" in vectors
check_vector_lengths()
vectors = host_vectors(vectors, gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode())
proof["rung2"]["suites"]=dict(Counter(re.findall(r"pub fn test_sw_(\w+)_\d+\(",vectors)))
if sys.argv[1:] == ["seeds"]:
    check(run,shared,src.read_text(),vectors,d,laser,proof["rung2"])
    sys.exit(0)
if sys.argv[1:] == ["focus"]:
    replay(vectors)
    build()
    generate(2000,alternate=0x5eed_a0d1_7000_0001)
    sys.exit(0)
assert not sys.argv[1:], sys.argv
replay(vectors)
build()
generate(alternate=0x5eed_a0d1_7000_0001)
check(run,shared,src.read_text(),vectors,d,laser,proof["rung2"])
from provenance import check as verify_surveys
proof["rung2"]["survey"]=verify_surveys(proof["compiler_pin"])
integrate(rust,d,env,run,proof["rung3"],has_crc)
assert src.read_text()==prefix+raw
assert env["K_PIN"] in sp.check_output([laser,"--version"],text=True)
out=Path("evidence.json.tmp")
out.write_text(json.dumps(proof,indent=2)+"\n")
out.replace("evidence.json")
