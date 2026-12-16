import report
import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

d = Path(os.environ["TMPDIR"])
stock = d/"stock"
laser = os.environ["LASER"]
def compiler_revision():
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert pin == os.environ.get("LASER_PIN",pin)
    if os.environ.get("KPORT"):
        manifest=Path(os.environ["KPORT"])/"compiler-pin"
        if manifest.is_file():
            assert pin==manifest.read_text().strip(), "sourced pin is stale"
    return pin

pin = compiler_revision()
assert re.fullmatch("[0-9a-f]{40}",pin)
def check_pin():
    assert pin==compiler_revision(), "compiler changed during check"
check_pin()
binary=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
bench = sys.argv[1:] == ["bench"]
evidence = d/"evidence.json"
log = []
def run(*args, bad=False, panic=None):
    cmd = list(map(str,args))
    log.append(shlex.join(cmd).replace(str(d),"$TMPDIR").replace(laser,"$LASER").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR"))
    p = subprocess.run(cmd, text=True, capture_output=True)
    if bad and cmd[:2]==[laser,"test"]: assert p.returncode==1, p.stderr[-800:]
    if (p.returncode != 0) != bad:
        print(log[-1],p.stdout[-1800:],p.stderr[-1800:])
        raise SystemExit(1)
    if panic:
        assert panic in p.stderr, p.stderr[-500:]
    return p.stdout

def rust(name, *extra):
    run("rustc","--edition=2021","-O","-Clto=thin","-Ccodegen-units=1","-Cpanic=abort",*search,
        "--extern","exact_data_seam="+artifacts["exact_data_seam"],
        "--extern","serde_json="+artifacts["serde_json"],
        "--extern","exact_num="+artifacts["exact_num"],
        "--extern","exact_plan="+artifacts["exact_plan"],
        f"oracle/{name}.rs","-o",d/name,*extra)

order = Path("order").read_text().split()
files = {name: re.sub(r"(?m)^from .* import .*","",Path(name+".lsrk").read_text()) for name in order}
def checked_join(parts):
    code="\n".join(parts)
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) (\w+)",code)
    assert len(set(names))==len(names),[k for k in set(names) if names.count(k)>1]
    missing=set(re.findall(r"\b((?:seam|base|jv|gr|num|plan|canvas)_\w+)\(",code))-set(names)
    assert not missing,missing
    return code
source = checked_join(files.values())
lib = d/"seam.lsrk"
lib.write_text(source)
native_files={name:Path(name+".lsrk").read_text() for name in Path("order-native").read_text().split()}
native_source=checked_join([*files.values(),*native_files.values()])
host=d/"host.lsrk"
host.write_text(native_source)
stack=["--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576"]
if sys.argv[1:] == ["k-only"]:
    run(laser,"build",lib,"--release","--lean","--target=wasm32",*stack,"-o",d/"seam.wasm")
    run(laser,"build",host,"--release","--lean","--target=native64","--static-lib",d/"host.a")
    run(laser,"build",host,"--release","--lean","--target=wasm32",*stack,"-o",d/"host.wasm")
    check_pin()
    print("K-only Wasm and hosted archive built with",pin)
    sys.exit()
rustc=run("rustc","--version").strip()
assert rustc.startswith("rustc "+os.environ["RUSTUP_TOOLCHAIN"]+" "),rustc
os.environ["CARGO_TARGET_DIR"]=str(d/"stock-target")
reference = run("bash","oracle/stock.sh")
counts = [int(x) for x in re.findall(r"test result: ok. (\d+) passed",reference)]
assert counts[:5] == [5,60,2,31,28] and sum(counts)==127,counts
print("Reference",counts)
messages=run("cargo","build","--target-dir",os.environ["CARGO_TARGET_DIR"],"--message-format=json","--offline","--locked","--manifest-path",stock/"Cargo.toml","--release","-p","exact-data-seam")
artifacts={j["target"]["name"]:j["filenames"][0] for j in map(json.loads,messages.splitlines())
           if j.get("reason")=="compiler-artifact" and j["profile"]["opt_level"]=="3"}
directories = sorted({str(Path(f).parent) for j in map(json.loads,messages.splitlines())
                      for f in j.get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))})
search=[flag for directory in directories for flag in ("-L","dependency="+directory)]
run(laser,"build",lib,"--release","--lean","--emit-abi",d/"abi","--static-lib",d/"libseam.a")
if bench:
    rust("bench","-L",d,"-lstatic=seam")
    import resource
    pid = subprocess.Popen([d/"bench"])
    _,status,usage = os.wait4(pid.pid,0)
    pid.returncode=os.waitstatus_to_exitcode(status)
    assert pid.returncode==0
    print("peak RSS bytes",usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
    sys.exit()
import resource
resource.setrlimit(resource.RLIMIT_CORE,(0,0))
rust("generated","-L",d,"-lstatic=seam")
generated=int(run(d/"generated"))
assert generated==1_000_000
print("Generated rounds",generated)
proof = {}
for target_name in ("native64","wasm32"):
    j=json.loads(run(laser,"verify",lib,"--lean","--target="+target_name,"--json"))
    assert j["ok"] and j["lean_certify_ok"]
    a,t=j["lean_approved_sites"],j["lean_total_sites"]
    proof[target_name]=dict(approved=a,residual=t-a,functions=j["total_fns"])
print("Lean",proof)
sys.path.insert(0,"oracle")
import fixture
fixture.prepare(d)
rust("vectors")
vectors=run(d/"vectors")
(d/"vectors.txt").write_text(vectors)
native_lines=[x for x in vectors.splitlines() if x.startswith(("seam_request_socket_error(", "seam_test_untyped(", "seam_test_declared(", "seam_test_projection(", "seam_test_pointer("))]
lines=[x for x in vectors.splitlines() if x not in native_lines]
source+="\n"+Path("oracle/tests.lsrk").read_text()
from fault import render,probes
guards=Path("oracle/guards.lsrk").read_text()+"\n"+Path("oracle/audit_guards.lsrk").read_text()
private=[n+"()" for n in re.findall(r"(?m)^fn (seam_guard_\w+)\(",guards)]
encoding_probes,checks=probes(source,"encoding")
private+=checks
source+="\n"+guards+"\n"+encoding_probes
tests=render(lines+private)
replay=d/"replay.lsrk"
replay.write_text(source+tests)
native_replay=d/"native_replay.lsrk"
native_guards=Path("oracle/native_guards.lsrk").read_text()
private_host=[n+"()" for n in re.findall(r"(?m)^fn (seam_guard_\w+)\(",native_guards)]
plan_probes,checks=probes(native_source,"lib")
private_host+=checks
host_tests=render(native_lines+private_host)
native_replay.write_text(native_source+"\n"+Path("oracle/native.lsrk").read_text()+"\n"+native_guards+"\n"+plan_probes+host_tests)
result=report.tests(run(laser,"test",replay,"--json"),replay)
assert result["ok"] and result["passed"]==tests.count("pub fn test_") and len(result["arms"])==3
print("Replay",len(lines),result)
wasm=d/"replay.wasm"
run(laser,"build",replay,"--release","--lean","--target=wasm32",*stack,"-o",wasm)
n=int(run("node","oracle/wasm.js",wasm))
assert n==tests.count("pub fn test_")
j=json.loads(run(laser,"verify",host,"--lean","--target=native64","--json"))
assert j["ok"] and j["lean_certify_ok"]
proof["hosted"]=dict(approved=j["lean_approved_sites"],residual=j["lean_total_sites"]-j["lean_approved_sites"],functions=j["total_fns"])
hosted=report.tests(run(laser,"test",native_replay,"--target=native64","--json"),native_replay)
assert hosted["ok"] and hosted["passed"]==host_tests.count("pub fn test_")+2 and len(hosted["arms"])==3
print("Hosted",len(native_lines),hosted)
run(laser,"build",native_replay,"--release","--lean","--target=wasm32",*stack,"-o",d/"host.wasm")
host_wasm=int(run("node","oracle/wasm.js",d/"host.wasm"))
assert host_wasm==hosted["passed"],host_wasm
(d/"native").mkdir(exist_ok=True)
native_lib=d/"native/seam.lsrk"
native_lib.write_text(native_source)
run(laser,"build",native_lib,"--target=native64","--release","--lean","--emit-abi",d/"abi","--static-lib",d/"libseam.a")
os.environ["CARGO_TARGET_DIR"]=str(d/"overlay-target")
bindings=run("python3","oracle/adapter/install.py").splitlines()
trace=d/"trace"
trace.mkdir()
os.environ["SEAM_TRACE"]=str(trace)
integrated=run("cargo","test","--target-dir",os.environ["CARGO_TARGET_DIR"],"--offline","--locked","--manifest-path",d/"integrated/Cargo.toml","-p","exact-data-seam","-p","exact-logic-abi")
integrated_counts=[int(x) for x in re.findall(r"test result: ok. (\d+) passed",integrated)]
assert integrated_counts==[60,2,31,1,0],integrated_counts
print("Integration",len(bindings),integrated_counts)
# Send the same inputs through the adapter and compare complete records.
messages=run("cargo","build","--target-dir",os.environ["CARGO_TARGET_DIR"],"--manifest-path",d/"integrated/Cargo.toml",
             "--offline","--locked","--message-format=json","-p","exact-data-seam")
libraries={j["target"]["name"]:f for j in map(json.loads,messages.splitlines())
           for f in j.get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))}
args=["rustc","--edition=2021","-Awarnings","-L",d]
for directory in sorted({str(Path(f).parent) for f in libraries.values()}):
    args.extend(["-L","dependency="+directory])
for name in ("exact_data_seam","serde_json","exact_plan","exact_num"):
    args.extend(["--extern",name+"="+libraries[name]])
run(*args,"--cfg","seam_overlay","oracle/vectors.rs","-o",d/"overlay-vectors")
paired=run(d/"overlay-vectors")
if paired!=vectors:
    (d/"overlay-vectors.txt").write_text(paired)
    raise SystemExit("Adapter mismatch. Compare $TMPDIR/vectors.txt with $TMPDIR/overlay-vectors.txt")
print("Adapter matched",len(paired.splitlines()))
entries=run(d/"vectors","entries")
via_k=run(d/"overlay-vectors","entries")
assert entries==via_k,(entries,via_k)
assert 'declared ["' in entries
controls={"seam_encoding_str":"field ","seam_grants_redacted":"redacted ",
          "seam_grants_list":"declared ","seam_failure_parse":"failure "}
for symbol,prefix in controls.items():
    os.environ["SEAM_POISON"]=symbol
    try:
        changed=run(d/"overlay-vectors","entries")
    finally:
        del os.environ["SEAM_POISON"]
    def rows(text):
        return [x for x in text.splitlines() if x.startswith(prefix)]
    assert rows(entries) and rows(entries)!=rows(changed),symbol+" does not affect the public answer"
print("ABI controls",list(controls))
scale={exe:run(d/exe,"scale").splitlines() for exe in ("vectors","overlay-vectors")}
print("Scaling (ns)",scale)
panics=["absent-request","absent-reply"]
for exe in ["vectors","overlay-vectors"]:
    for case in panics:
        run(d/exe,case,bad=True,panic="a declared source")
print("Stock and overlay panics",panics)
assert len(set(bindings))==len(bindings)
print("Observed",len(list(trace.iterdir())),"ABI edges before extra dependents")
import grammar
grammar_rounds=grammar.compare(d,run,rust)
assert grammar_rounds==1_000_000
print("Public API generated rounds",grammar_rounds)
import mutate
refused=mutate.check(d,files,lines+private,render,run,laser,native_files,native_lines+private_host)
print("Mutations refused",len(refused))
check_pin()
assert binary==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
data=dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler=pin,compiler_source="K_PIN or LASER_PIN",
    portable_library_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),
    binary_sha256=binary, rustc=rustc, aggregate_vectors=len(vectors.splitlines()),
    host=platform.platform(),reference=counts,commands=log,
    k_sha256=hashlib.sha256(source.encode()).hexdigest(),
    hosted_sha256=hashlib.sha256(native_source.encode()).hexdigest(),
    rung3=dict(scope="Selected bodies only",installed=bindings,grammar_rounds=grammar_rounds,panics=panics,controls=controls,scale_ns=scale,entry_rows=len(entries.splitlines()),counts=integrated_counts,paired_vector_rows=len(paired.splitlines())),rung1=proof,rung2=dict(portable=result,generated_rounds=generated,hosted=hosted,native_vectors=len(native_lines),vectors=len(lines),tests=tests.count("pub fn test_"),private=private,native_private=private_host,arms=result["arms"],wasm=n,host_wasm=host_wasm,refused=refused))
evidence.write_text(json.dumps(data,indent=2)+"\n")
