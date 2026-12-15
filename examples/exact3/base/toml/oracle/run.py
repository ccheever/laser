"""Rebuild standalone K, replay Rust vectors, and test the scratch overlay."""
import hashlib
import tempfile
from adapter.run import prepare
from mutate import mutations
import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

scratch = Path(os.environ["TMPDIR"])
work = Path(tempfile.mkdtemp(dir=scratch,prefix="toml-"))
os.environ["LIBDIR"]=str(work)
os.environ["BINDINGS"]=str(work/"reader.rs")
tools = work/"bin"
tools.mkdir(exist_ok=True)
if sys.platform=="darwin":
    # LLVM 21 ld64.lld cannot read the Xcode SDK's arm64e.x1 stubs.
    clang = tools/"clang"
    clang.write_text(f"""#!{sys.executable}
import os,sys
cc={shutil.which('clang')!r}
os.execv(cc,[cc]+[arg for arg in sys.argv[1:] if arg!='-fuse-ld=lld'])
""")
    clang.chmod(0o755)
    if not (tools/"ar").exists(): (tools/"ar").symlink_to(shutil.which("llvm-ar"))
    os.environ["PATH"]=str(tools)+":"+os.environ["PATH"]
laser = os.environ["LASER"]
rust = Path(os.environ["RUST_TREE"])
lock = (rust / "Cargo.lock").read_text()
pin = re.search(r'name = "toml"\nversion = "([^"]+)"', lock)[1]
assert pin == "1.2.3+spec-1.1.0"
info = dict(toml=pin, rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
            compiler_pin=Path(os.environ["KPORT"], "compiler-pin").read_text().strip()
            if "KPORT" in os.environ else "dc92ac9bdf9c69cb80b57c2959c232341494323a",
            compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
            host=platform.platform())
cargo = ["--offline", "--locked", "--manifest-path", "oracle/Cargo.toml"]
bin_dir = Path(os.environ["CARGO_TARGET_DIR"]) / "release"

def run(*cmd, rung=2):
    commands = info.setdefault(f"rung{rung}", {}).setdefault("commands", [])
    commands.append(shlex.join(map(str,cmd)).replace(str(work),"$WORK").replace(laser,"$LASER").replace(str(bin_dir),"$BIN"))
    print(commands[-1],flush=True)
    p = subprocess.run(cmd, stdout=subprocess.PIPE, text=True)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def digest(data):
    return hashlib.sha256(data).hexdigest()


def linked(binary,*extra):
    run("cargo","rustc","--release","--bin",binary,*extra,*cargo,"--",
        "-Lnative="+str(work),"-lstatic=reader")


parts=[Path(x) for x in ["vendor/base/text.lsrk","vendor/base/number.lsrk",
                        "position.lsrk","reader.lsrk"]]
info["sources"]={str(p):digest(p.read_bytes()) for p in parts}
code="\n".join(re.sub(r"(?m)^from .*\n","",p.read_text()) for p in parts)
source=work/"reader.lsrk"
source.write_text(code)
for target in ["native64","wasm32"]:
    proof=json.loads(run(laser,"verify",source,"--target="+target,"--lean","--json",rung=1))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    info["rung1"][target]=dict(approved=n,residual=proof["lean_total_sites"]-n)
build=run(laser,"build",source,"--lean","--release","--target=native64",
          "--emit-abi",work,"--static-lib",work/"libreader.a",rung=1)
for name in ("base_toml","base_toml_get","base_toml_position"):
    assert name+"  certify no_alloc (compiler checks passed)" in build
info["rung1"]["no_alloc"]=3
if sys.argv[1:]==["bench"]:
    linked("timing","--features","memory")
    print(run(bin_dir/"timing"),end="")
    linked("timing")
    print(run(bin_dir/"timing"),end="")
    sys.exit(0)
assert not sys.argv[1:]
run(laser,"build",source,"--target=wasm32","--lean","--release","-o",work/"reader.wasm",rung=1)
meta = json.loads(run("cargo","metadata","--format-version","1", *cargo))
crate = next(Path(p["manifest_path"]).parent for p in meta["packages"] if p["name"]=="toml")
errors = (crate / "src/de/error.rs").read_text()
pos = errors[errors.index("fn translate_position("):].split("\n}",1)[0]+"\n}\n"
cases = re.findall(r'let input = (b".*?");\s+let index = (.*?);',errors)
assert len(cases)==8
pos += "const CASES: &[(&[u8], usize)] = &[\n"
for b,i in cases + [('b"\\xc3\\xa9"',1),('b"\\xc3\\xa9"',0),('b"\\n"',1)]:
    pos += f"({b}, {str(i).replace('input',b)}),\n"
pos += "];\n"
(work/"position.rs").write_text(pos)
os.environ["POSITION"] = str(work/"position.rs")
run("cargo","build","--release","--bin","vectors",*cargo)
vectors = run(bin_dir/"vectors")
cases=(work/"index.txt").read_text().splitlines()
r2=info["rung2"]
r2.update(suite="toml-test-data 2.14.1",documents=len(cases),positions=11,
          fixtures=sum(" valid/" in x or " invalid/" in x for x in cases),
          boundaries=sum(" edge" in x for x in cases),
          fixture_edits=sum(" corpus" in x for x in cases),
          seeded=sum(" fuzz" in x for x in cases),
          vectors_sha256=digest((work/"vectors.bin").read_bytes()))
assert r2["fixtures"]==783
contracts=Path("oracle/contracts.lsrk").read_text()
staging=work/"imports"
staging.mkdir()
for p in parts:
    shutil.copy(p,staging)
consumer=staging/"consumer.lsrk"
consumer.write_text(Path("oracle/imports.lsrk").read_text()+contracts)
r2["imports"]=json.loads(run(laser,"test",consumer,"--json"))["passed"]
assert r2["imports"]==1
tests="\n"+Path("oracle/replay.lsrk").read_text()+"\n"+contracts+"\n"+vectors
replay=work/"replay.lsrk"
replay.write_text(code+tests)
verdict=json.loads(run(laser,"test",replay,"--json"))
assert verdict["ok"] and verdict["passed"]==tests.count("pub fn test_")
assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
r2.update(tests=verdict["passed"],arms=verdict["arms"])
run(laser,"build",replay,"--target=wasm32","--lean","--release","-o",work/"replay.wasm")
r2["wasm_tests"]=int(run("node","oracle/wasm.js",work/"replay.wasm"))
assert r2["wasm_tests"]==verdict["passed"]
linked("compare")
r2["native"]=run(bin_dir/"compare","1000000").splitlines()
print(*r2["native"],sep="\n",flush=True)
manifest=prepare(work,crate,rust)
log=run("cargo","test","--offline","--locked","--release","--manifest-path",manifest,
        "-p","toml","-p","exact-piece-table","--no-fail-fast",rung=3)
(work/"tests.log").write_text(log)
passed=[int(n) for n in re.findall(r"test result: ok. (\d+) passed",log)]
assert sorted(passed)==[0,1,5,8,9],log
info["rung3"].update(toml_units=8,toml_doctests=9,piece_units=1,piece_tests=5,
                    hooks=["DeTable::parse","translate_position"])
r2["commands"].append("$LASER test $WORK/mut_<seed>.lsrk --json (each oracle/mutations.tsv row)")
r2["mutations"]=mutations(laser,work,code,tests)
Path("evidence.json").write_text(json.dumps(info,indent=2)+"\n")
print("TOML checks passed",len(cases),"documents,",len(r2["mutations"]),"mutations")
