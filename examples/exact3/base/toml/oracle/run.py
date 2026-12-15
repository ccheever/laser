import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

scratch = Path(os.environ["TMPDIR"])
work = scratch / "toml"
work.mkdir(exist_ok=True)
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
            compiler_pin=Path(os.environ["KPORT"], "compiler-pin").read_text().strip(),
            host=platform.platform())
cargo = ["--offline", "--locked", "--manifest-path", "oracle/Cargo.toml"]
bin_dir = Path(os.environ["CARGO_TARGET_DIR"]) / "release"

def run(*cmd, rung=2):
    commands = info.setdefault(f"rung{rung}", {}).setdefault("commands", [])
    commands.append(shlex.join(map(str,cmd)).replace(str(work),"$WORK").replace(laser,"$LASER").replace(str(bin_dir),"$BIN"))
    p = subprocess.run(cmd, stdout=subprocess.PIPE, text=True)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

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
source = (work/"reader.lsrk")
code = Path("vendor/base/text.lsrk").read_text()+"\n"+Path("position.lsrk").read_text()
source.write_text(code+"\n"+vectors)
tests = json.loads(run(laser,"test",source,"--json"))
assert tests["ok"] and tests["passed"]==vectors.count("pub fn test_")
info["rung2"].update(tests=tests["passed"],arms=tests["arms"])
code += "\n"+Path("vendor/base/number.lsrk").read_text()+"\n"+Path("reader.lsrk").read_text()
source.write_text(code)
proof = json.loads(run(laser,"verify",source,"--lean","--json",rung=1))
assert proof["ok"] and proof["lean_certify_ok"]
n=proof["lean_approved_sites"]
info["rung1"].update(approved=n,residual=proof["lean_total_sites"]-n)
run(laser,"build",source,"--lean","--release","--emit-abi",work,"--static-lib",work/"libreader.a",rung=1)
run(laser,"build",source,"--target=wasm32","--lean","--release","-o",work/"reader.wasm",rung=1)
os.environ["BINDINGS"]=str(work/"reader.rs")
run("cargo","rustc","--release","--bin","compare",*cargo,"--","-Lnative="+str(work),"-lstatic=reader")
info["rung2"]["native"]=run(bin_dir/"compare","1000000").splitlines()
Path("evidence.json").write_text(json.dumps(info,indent=2)+"\n")
print(info)
