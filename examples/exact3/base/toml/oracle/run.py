"""Rebuild standalone K, replay Rust vectors, and test the scratch overlay."""
import hashlib
from bounded import bounded
import tempfile
from adapter.run import prepare
from mutate import mutations
from schema import generate
import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

scratch = Path(os.environ["TMPDIR"])
work = Path(tempfile.mkdtemp(dir=scratch,prefix="toml-"))
os.environ["LIBDIR"]=str(work)
os.environ["BINDINGS"]=str(work/"reader.rs")
from linker import prepare_linker
prepare_linker(work)
laser = os.environ["LASER"]
rust = Path(os.environ["RUST_TREE"])
lock = (rust / "Cargo.lock").read_text()
pin = re.search(r'name = "toml"\nversion = "([^"]+)"', lock)[1]
assert pin == "1.2.3+spec-1.1.0"
info = dict(toml=pin, rust_pin=os.environ.get("EXACT3_PIN"),
            rustc=subprocess.check_output(["rustc","--version"],text=True,timeout=20).strip(),
            rust_lock_sha256=hashlib.sha256((rust/"Cargo.lock").read_bytes()).hexdigest(),
            compiler_pin=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
            compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
            host=platform.platform())
cargo = ["--offline", "--locked", "--manifest-path", "oracle/Cargo.toml"]
bin_dir = Path(os.environ["CARGO_TARGET_DIR"]) / "release"

def run(*cmd, rung=2):
    commands = info.setdefault(f"rung{rung}", {}).setdefault("commands", [])
    commands.append(shlex.join(map(str,cmd)).replace(str(work),"$WORK").replace(laser,"$LASER").replace(str(bin_dir),"$BIN"))
    print(commands[-1],flush=True)
    p = bounded(cmd, stdout=subprocess.PIPE, text=True, timeout=600)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def digest(data):
    return hashlib.sha256(data).hexdigest()


def linked(binary,*extra):
    run("cargo","rustc","--release","--bin",binary,*extra,*cargo,"--",
        "-Lnative="+str(work),"-lstatic=reader")


descriptor=generate(rust,work)
assert 'd: b"'+descriptor+'"' in Path('projection.lsrk').read_text(), "stale Exact3 schema table"
parts=[Path(x) for x in ["vendor/base/fields.lsrk","vendor/base/text.lsrk","vendor/base/number.lsrk",
                        "position.lsrk","reader.lsrk","diagnostic.lsrk","projection.lsrk","render.lsrk","map.lsrk"]]
info["sources"]={str(p):digest(p.read_bytes()) for p in parts}
snapshots=Path("../snapshot")
for file in sorted(Path("vendor/base").glob("*.lsrk")):
    matches=[p.name for p in sorted(snapshots.glob("[0-9][0-9][0-9]")) if (p/file.name).is_file()
             and (p/file.name).read_bytes()==file.read_bytes()]
    if not snapshots.is_dir():
        pins=json.loads(Path("oracle/snapshot.json").read_text())
        matches=[name for name in sorted(pins) if digest(file.read_bytes())==pins[name].get(file.name)]
    assert matches, f"{file} differs from all published snapshots"
    print(file,"snapshot",matches[-1],flush=True)
    info.setdefault("snapshot",{})[str(file)]=matches[-1]
published=snapshots/"007"/"toml"
if published.is_dir():
    for name in ["reader.lsrk","position.lsrk"]:
        assert (published/name).read_bytes()==Path(name).read_bytes(), f"snapshot 007 mismatch in {name}"
    info["published_reader"]="007"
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
exports=("base_toml","base_toml_sorted","base_toml_get","base_toml_position","base_toml_diagnostic","base_toml_context","base_toml_write","base_toml_project","base_toml_render",
         "base_toml_balance","base_toml_new","base_toml_view","base_toml_at","base_toml_insert",
         "base_toml_remove","base_toml_extend","base_toml_retain")
for name in exports:
    assert name+"  certify no_alloc (compiler checks passed)" in build
info["rung1"]["no_alloc"]=len(exports)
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
(work/"vectors.lsrk").write_text(vectors)
assert vectors==Path("oracle/vectors.lsrk").read_text(), f"stale vectors, see {work}"
cases=(work/"index.txt").read_text().splitlines()
r2=info["rung2"]
r2.update(suite="toml-test-data 2.14.1",documents=len(cases),positions=vectors.count("pub fn test_position_"),
          vectors_k_sha256=digest(vectors.encode()),
          fixtures_sha256=digest(Path("oracle/fixtures.tsv").read_bytes()),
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
assert r2["imports"]==2
tests="\n"+Path("oracle/replay.lsrk").read_text()+"\n"+contracts+"\n"+vectors
# Only the scratch FFI copy has the bypass switch. A skipped entry
# returns an empty result and leaves all caller storage untouched.
skip_groups={"compare":["base_toml","base_toml_sorted","base_toml_get","base_toml_diagnostic","base_toml_position","base_toml_context"],
             "schema":["base_toml_project"],"render":["base_toml_render"],
             "maps":["base_toml_"+x for x in ("new","at","view","insert","remove","extend","retain")]}
bindings=Path(os.environ["BINDINGS"])
ffi=bindings.read_text()
for names in skip_groups.values():
    for name in names:
        start=ffi.index("pub fn "+name+"(")
        pos=ffi.index("{",start)+1
        result="false" if "Result<bool" in ffi[start:pos] else ("-1" if "Result<i64" in ffi[start:pos] else "0")
        ffi=ffi[:pos]+f"""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("SKIP_K").as_deref() == Ok("{name}")) {{
        eprintln!("skipped {name}");
        return Ok({result});
    }}
"""+ffi[pos:]
bindings.write_text(ffi)
run("cargo","build","--release","--bin","escapes",*cargo)
ranges=run(bin_dir/"escapes")
assert 'ranges=b"'+ranges+'"' in Path("projection.lsrk").read_text()
r2["unicode_sha256"]=digest(ranges.encode())
linked("schema")
typed=run(bin_dir/"schema","vectors")
assert typed==Path("oracle/projections.lsrk").read_text()
project_tests=Path("oracle/project_tests.lsrk").read_text()+"\n"+typed
r2["projection_tests"]=project_tests.count("pub fn test_")
r2["projection_sha256"]=digest(typed.encode())
linked("render")
rendered=run(bin_dir/"render","vectors")
assert rendered==Path("oracle/renderings.lsrk").read_text()
render_tests=Path("oracle/render_tests.lsrk").read_text()+"\n"+rendered
r2["render_sha256"]=digest(rendered.encode())
r2["render_tests"]=render_tests.count("pub fn test_")
map_tests=Path("oracle/map_tests.lsrk").read_text()
r2["map_tests"]=map_tests.count("pub fn test_")
all_tests=tests+"\n"+project_tests+"\n"+render_tests+"\n"+map_tests
replay=work/"replay.lsrk"
replay.write_text(code+all_tests)
verdict=json.loads(run(laser,"test",replay,"--json"))
assert verdict["ok"] and verdict["passed"]==all_tests.count("pub fn test_")
assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
r2.update(tests=verdict["passed"],arms=verdict["arms"])
run(laser,"build",replay,"--target=wasm32","--lean","--release","-o",work/"replay.wasm")
r2["wasm_tests"]=int(run("node","oracle/wasm.js",work/"replay.wasm"))
assert r2["wasm_tests"]==verdict["passed"]
linked("compare")
r2["native"]=run(bin_dir/"compare","1000000").splitlines()
print(*r2["native"],sep="\n",flush=True)
r2["schemas"]=run(bin_dir/"schema","1000000").splitlines()
print(*r2["schemas"],sep="\n",flush=True)
r2["render"]=run(bin_dir/"render","1000000").splitlines()
print(*r2["render"],sep="\n",flush=True)
linked("maps")
r2["maps"]=run(bin_dir/"maps","1000000").splitlines()
print(*r2["maps"],sep="\n",flush=True)
r2["bypasses"]=[]
for program,names in skip_groups.items():
    for name in names:
        cmd=[bin_dir/program,"4"]
        r2["commands"].append(f"SKIP_K={name} $BIN/{program} 4")
        result=bounded(cmd,env=dict(os.environ,SKIP_K=name),stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT,text=True,timeout=30)
        assert result.returncode and "skipped "+name in result.stdout and "panicked" in result.stdout,(name,result.stdout[-500:])
        r2["bypasses"].append(name)
        print("refused bypass",name,flush=True)
manifest=prepare(work,crate,rust)
cmd=["cargo","test","--offline","--locked","--release","--manifest-path",manifest,
     "-p","toml","-p","exact-piece-table","--no-fail-fast"]
log=run(*cmd,rung=3)
(work/"tests.log").write_text(log)
passed=[int(n) for n in re.findall(r"test result: ok. (\d+) passed",log)]
regressions=len(re.findall(r"^test bridge::\w+ \.\.\. ok$",log,re.M))
assert len(passed)==5 and passed[0] and passed[1] and passed[2]>regressions>=5 and passed[4],log
for call in ["parse","position","base_toml_sorted","base_toml_position","base_toml_diagnostic","base_toml_render","base_toml_context"]:
    key,val=("SKIP_K",call) if call.startswith("base_") else ("SKIP_TOML_"+call,"1")
    info["rung3"]["commands"].append(f"{key}={val} "+shlex.join(map(str,cmd)).replace(str(work),"$WORK"))
    bypass=bounded(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=600,
                   env=dict(os.environ,**{key:val}))
    (work/f"skip-{call}.log").write_text(bypass.stdout)
    failed=sum(map(int,re.findall(r"test result: FAILED.*?(\d+) failed",bypass.stdout)))
    assert bypass.returncode and failed,bypass.stdout[-1000:]
    if key=="SKIP_K":
        assert "skipped "+call in bypass.stdout,bypass.stdout[-1000:]
    info["rung3"][f"skip_{call}_failed"]=failed
    print("refused bypass",call,failed,flush=True)
answers=(work/"diagnostics.rs").read_bytes()
info["rung3"].update(toml_units=passed[2]-regressions,adapter_regressions=regressions,
                    diagnostic_inputs=answers.count(b"\n")-2,diagnostic_sha256=digest(answers),
                    toml_doctests=passed[4],piece_units=passed[0],piece_tests=passed[1],
                    hooks=["DeTable::parse","translate_position","DeInteger::to_i64","DeFloat::to_f64","Error::fmt context"])
r2["commands"].append("$LASER test $WORK/mut_<seed>.lsrk --json (each oracle/mutations.tsv row)")
core="\n".join(re.sub(r"(?m)^from .*\n","",p.read_text()) for p in parts[:6])
def implementation(group):
    prefix=implementation("render") if group=="projection" else core
    return prefix+"\n"+re.sub(r"(?m)^from .*\n","",Path(group+".lsrk").read_text())
r2["mutations"]=mutations(laser,work,core,tests)
r2["project_mutations"]=mutations(laser,work,implementation("projection"),project_tests,"project")
r2["render_mutations"]=mutations(laser,work,implementation("render"),render_tests,"render")
r2["map_mutations"]=mutations(laser,work,implementation("map"),map_tests,"map")
from encoders import check as check_encoders
check_encoders(work,info)
print("Fresh evidence",work/"evidence.json")
(work/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
print("TOML checks passed",len(cases),"documents,",sum(len(v) for k,v in r2.items() if k.endswith("mutations")),"mutations")
