"""One reproducible join. No changes to the reference or the compiler."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import resource
import shlex
import subprocess as sp
import sys

lane = Path(os.environ["LANE_ROOT"])
d = lane / "scratch/web"
d.mkdir(exist_ok=True)
laser = os.environ["LASER"]
pin = Path(os.environ["KPORT"]) / "compiler-pin"
exe = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
bench = sys.argv[1:] == ["bench"]
assert bench or not sys.argv[1:]
rust = lane / "rust/store/web"
sources = ["vendor/api/" + n for n in ["utf8", "bytes", "api", "batch"]]
sources += ["vendor/files/utf8", "vendor/files/files", "types", "A/crc", "A/format", "A/header", "A/manifest"]
raw = "\n".join(Path(s + ".lsrk").read_text() for s in sources)
src = d / "web.lsrk"
src.write_text(raw)
proof = {"rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         "compiler_pin": pin.read_text().strip(), "host": platform.platform(),
         "sources": sources, "sha256": hashlib.sha256(raw.encode()).hexdigest(),
         "rung1": {"commands":[]}, "rung2": {"commands":[]}, "wasm32": {"commands":[]},
         "rung3": {"commands":[], "passed":0}}
cargo = ["--offline", "--locked", "--release", "--manifest-path", "oracle/Cargo.toml"]
env = dict(os.environ, SW_INPUT=str(d/"input.rs"), SW_BINDINGS=str(d/"web.rs"))
random = (rust / "src/native/crc_tests.rs").read_text().split("fn random(",1)[1]
(d/"input.rs").write_text("fn random(" + random.split("\n}",1)[0] + "\n}\n")


# Compile the original crate-private codec source as an extra module.
# Public vectors always use the dependency. Never edit the reference.
private = d / "format"
private.mkdir(exist_ok=True)
for path,src_file in [(private/"mod.rs","format.rs"),(private/"native.rs","format/native.rs")]:
    path.unlink(missing_ok=True)
    path.symlink_to(rust / "src" / src_file)
later=(rust/"tests/checks/headers.rs").read_text().split("const LATER:",1)[1].split("];",1)[0]
(d/"private.rs").write_text(f'#[path="{private}/mod.rs"] mod format;\nconst LATER:{later}];\n')
env.update(SW_PRIVATE=str(d/"private.rs"))


def run(section, *args, mutant=False, **kwargs):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    proof[section]["commands"].append(cmd)
    p = sp.run(args, text=True, capture_output=True, env=env, **kwargs)
    if bool(p.returncode) != mutant:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def build():
    run("rung1",laser,"build",src,"--target=native64","--release","--lean",
        "--emit-abi",d,"--static-lib",d/"libweb.a")


def verify(target, section):
    p=json.loads(run(section,laser,"verify",src,"--lean","--target="+target,"--json"))
    assert p["ok"] and p["lean_certify_ok"]
    approved=p["lean_approved_sites"]
    proof[section].update(approved=approved,residual=p["lean_total_sites"]-approved,
                          functions=p["verified_fns"])
    print(target,approved,"approved of",p["lean_total_sites"],flush=True)


def check():
    run("rung2","cargo","build",*cargo,"--features","monitor","--bin","web-vectors")
    vectors=run("rung2",exe/"web-vectors")
    tests=d/"replay.lsrk"
    (d/"vectors.lsrk").write_text(vectors)
    tests.write_text(raw+"\n"+vectors)
    count=vectors.count("pub fn test_sw_")
    result=json.loads(run("rung2",laser,"test",tests,"--json"))
    assert result["ok"] and result["passed"]==count>0
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    info=proof["rung2"]
    info.update(tests=count,arms=result["arms"],vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),rejected=[])
    print("Three arms",count,flush=True)
    for suite,name,old,new in csv.reader(Path("oracle/mutations.tsv").read_text().splitlines(),delimiter="\t"):
        assert old in raw,old
        cases=[t for t in vectors.split("@export_abi") if "pub fn test_sw_"+suite+"_" in t]
        assert cases,suite
        mutant=d/(name+".lsrk")
        mutant.write_text(raw.replace(old,new,1)+"\n"+"".join("@export_abi"+t for t in cases))
        m=json.loads(run("rung2",laser,"test",mutant,"--json",mutant=True))
        assert m["failed"]>0,m
        info["rejected"].append({"name":name,"failed":m["failed"]})
        print("Rejected",name,m["failed"],flush=True)
    verify("native64","rung1")
    build()
    verify("wasm32","wasm32")
    run("wasm32",laser,"build",tests,"--target=wasm32","--release","--lean","-o",d/"web.wasm")
    wasm=int(run("wasm32","node","oracle/wasm.js",d/"web.wasm"))
    assert wasm==count
    proof["wasm32"]["passed"]=wasm
    print("Wasm",wasm,flush=True)


if bench:
    build()
    run("rung1","cargo","rustc",*cargo,"--bin","web-bench","--","-Lnative="+str(d),"-lstatic=web")
    # Use a fresh child to exclude compiler memory from the process peak.
    data=run("rung1","python3","-c",
        "import resource, subprocess, sys; subprocess.run(sys.argv[1:], check=True); "
        "print('combined_maxrss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)",exe/"web-bench")
    print(data,end="")
else:
    path=Path("evidence.json")
    path.unlink(missing_ok=True)
    check()
    assert proof["compiler_pin"]==pin.read_text().strip()
    path.write_text(json.dumps(proof,indent=2)+"\n")
