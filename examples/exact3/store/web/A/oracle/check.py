"""Build the A prefix of the shared join and compare it with Exact3."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys
from inputs import prepare_vectors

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
             host=platform.platform(), join_sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
             k_files=["A/"+f+".lsrk" for f in files], needs=[])
assert proof["rust_pin"] == "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
for section in ("rung1", "rung2", "wasm32", "rung3"):
    proof[section] = dict(commands=[])


def run(section, *args, cwd=None, fail=False, extra=None):
    cmd = shlex.join(list(map(str, args)))
    for path, key in [(laser,"LASER"), (d,"TMPDIR"), (target,"CARGO_TARGET_DIR"), (rust,"RUST_TREE")]:
        cmd = cmd.replace(str(path), "$" + key)
    proof[section]["commands"].append(cmd)
    p = sp.run(args, cwd=cwd, env={**env, **(extra or {})}, text=True, capture_output=True)
    if bool(p.returncode) != fail:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def prepare():
    harness.mkdir(exist_ok=True)
    shutil.copy(shared / "Cargo.lock", harness)
    manifest = (shared / "Cargo.toml").read_text().replace("../../../../../../rust/store", (rust/"store").as_posix())
    (harness/"Cargo.toml").write_text(manifest.split("[lib]")[0])
    main = (shared/"main.rs").read_text()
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
    assert {e["status"] for e in result["entries"]} == {"complete"}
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
if sys.argv[1:] == ["bench"]:
    run("rung1",laser,"build",src,"--target=native64","--release","--lean",
        "--emit-abi",d,"--static-lib",d/"libweb.a")
    run("rung1","cargo","rustc",*cargo,"--bin","web-bench","--","-Lnative="+str(d),"-lstatic=web")
    print(run("rung1", "python3", "-c",
        "import resource,subprocess,sys; subprocess.run(sys.argv[1:], check=True); "
        "print('combined_maxrss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))",
        target/"release/web-bench"),end="")
    sys.exit(0)
run("rung2","cargo","build",*cargo,"--features","observe","--bin","web-vectors")
vectors = run("rung2",target/"release/web-vectors")
(d/"vectors.lsrk").write_text(vectors)
replay(vectors)
(Path("oracle/evidence.json")).write_text(json.dumps(proof, indent=2)+"\n")
