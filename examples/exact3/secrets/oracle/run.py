from pathlib import Path
import re
from adapter.overlay import prepare
from adapter import controls
from adapter.observe import instrument, inventory, bypass
import hashlib, json, os, platform, shlex, subprocess as sp, sys

import shutil
from concurrent.futures import ThreadPoolExecutor
from functools import partial
import batch
import file_oracle
import sweep
rust = Path(os.environ["RUST_TREE"]).resolve()
work = Path(os.environ["TMPDIR"])
target = Path(os.environ["CARGO_TARGET_DIR"])
manifest = work / "oracle" / "Cargo.toml"
laser = os.environ["LASER"]
built = Path(laser).stat().st_mtime_ns
bench = sys.argv[1:] == ["bench"]
report = dict(rust_pin=os.environ["EXACT3_PIN"], compiler_pin=os.environ["K_PIN"],
              host=platform.platform(), entry="./check.sh",
              rung1={}, rung2={}, rung3={"status":"pending"})
evidence = Path("evidence.json")
commands = report["rung1"]["commands"] = []

def run(*args, cwd=None, reject=False, env=None, log=None):
    cmd = shlex.join([str(a) for a in args]).replace(laser,"$LASER")
    if cwd: cmd = "(cd " + str(cwd) + " && " + cmd + ")"
    for path,alias in [(work,"$TMPDIR"),(target,"$CARGO_TARGET_DIR"),(rust,"$RUST_TREE")]:
        cmd=cmd.replace(str(path),alias)
    (commands if log is None else log).append(cmd)
    p = sp.run(args,cwd=cwd,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+"\n"+p.stdout)
    return p.stdout

def verify(src, target):
    v=json.loads(run(laser,"verify",src,"--target="+target,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    a=v["lean_approved_sites"]
    return dict(approved=a,residual=v["lean_total_sites"]-a)

def held_build():
    # The owner compiler requires executable helpers in its entry file.
    # Include only the shared transition, excluding its public ABI wrapper.
    body=dict(batch.functions(Path("oauth.lsrk").read_text()))["sec_pending"]
    src=work/"held.lsrk"
    src.write_text(body.replace("pub fn ","fn ")+"\n"+Path("lease_state.lsrk").read_text())
    report["rung1"]["held_sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
    report["rung1"]["held"]=verify(src,"native64")
    run(laser,"build",src,"--owner","SecHeld","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"libheld.a")


def trail_build():
    held_build()
    # Keep both Rust comparison types verbatim, including derived equality.
    src=(rust/"secrets/src/file.rs").read_text()
    declarations=[]
    for typ in ("FileIdentity","SymlinkTraversal"):
        at=src.index("struct "+typ+" {")
        declarations.append(src[src.rindex("#[derive(",0,at):src.index("\n}",at)+2])
    (manifest.parent/"walk_types.rs").write_text("\n".join(declarations)+"\n")
    trail=work/"trail.lsrk"
    for path in [trail,work/"trail_types.lsrk"]:
        shutil.copyfile(path.name,path)
    report["rung1"]["trail_sha256"]=hashlib.sha256(join(["trail_types","trail"]).encode()).hexdigest()
    report["rung1"]["trail"]=verify(trail,"native64")
    run(laser,"build",trail,"--owner","SecTrail","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"libtrail.a")


def test():
    global commands
    report["rustc"]=run("rustc","--version").strip()
    if "SECRETS_APPLE_CLANG" in os.environ:
        report["native_linker"]=run(os.environ["SECRETS_APPLE_CLANG"],"--version").splitlines()[0]
    report["cargo"]=run("cargo","--version").strip()
    assert report["rustc"].split()[1]==(rust/"rust-toolchain.toml").read_text().split('"')[1]
    published=max(p for p in Path("../base/snapshot").iterdir() if p.name.isdigit())
    report["base"]={}
    for shared in Path("vendor/base").glob("*.lsrk"):
        assert shared.read_bytes()==(published/shared.name).read_bytes(), shared
        report["base"][shared.name]=published.name
        print(shared.name,"matches base",published.name,flush=True)
    src=work/"sec.lsrk"
    base=["vendor/grants/text","lib"]
    desktop=base+["vendor/grants/sha256","desktop"]
    files=base+["vendor/grants/sha256","vendor/grants/codec","file","directory","oauth","host"]
    slots=desktop+["vendor/grants/codec","oauth","vendor/base/radix","vendor/base/ignore","fields","slot","journal"]
    parts=slots+["error","android","file","directory","host","inspection"]
    body=join(parts)
    inspect_join(body)
    src.write_text(body)
    report["rung1"]["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    for arch in ["native64","wasm32"]:
        report["rung1"][arch]=verify(src,arch)
    run(laser,"build",src,"--target=native64","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"libsec.a")
    commands=report["rung2"]["commands"]=[]
    manifest.parent.mkdir(exist_ok=True)
    trail_build()
    for f in [*Path("oracle").glob("*.rs"),Path("oracle/Cargo.lock")]:
        shutil.copyfile(f,manifest.parent/f.name)
    manifest.write_text(Path("oracle/Cargo.toml").read_text().replace('"../../../../../rust/secrets"',json.dumps(str(rust/"secrets"))))
    run("cargo","build","--manifest-path",manifest,
        "--offline","--locked","--release","--bin","vectors",cwd=rust)
    if bench:
        env=dict(os.environ, BINDING=str(work/"native/sec.rs"))
        run("cargo","rustc","--manifest-path",manifest,
            "--offline","--locked","--release","--bin","pairs","--",
            "-Lnative="+str(work),"-lstatic=sec",cwd=rust,env=env)
        print("pair,rust_ns,k_ns,checksum")
        print(run(target/"release/pairs"),end="")
        # The paired binary reports its own RSS so compiler children are excluded.

        return
    generated()
    report["sweeps"]=sweep.recorded()
    commands=report["rung1"]["commands"]
    owner=work/"records.lsrk"
    owner.write_text(join(["types","memory","owner"]))
    inspect_join(owner.read_text())
    report["rung1"]["owner_sha256"]=hashlib.sha256(owner.read_bytes()).hexdigest()
    report["rung1"]["owner"]=verify(owner,"native64")
    run(laser,"build",owner,"--owner","SecRecords","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"librecords.a")
    with ThreadPoolExecutor(max_workers=1) as pool:
        cargo=pool.submit(integration)
        replay("errors",base+["error"])
        replay("slot",slots)
        replay("files",files)
        replay("lease_state",["vendor/grants/text","vendor/grants/sha256","vendor/grants/codec","oauth","lease_state"])
        replay("trail",["trail_types","trail"])
        replay("inspection",["vendor/grants/text","vendor/grants/sha256","vendor/grants/codec","directory","inspection"])
        replay("android",base+["android"])
        replay("desktop",desktop)
        replay("names",base)
        replay("memory",["vendor/grants/text","types","lib","memory"])
        cargo.result()
    arms=[v for v in report["rung2"].values() if isinstance(v,dict)]
    report["totals"]=dict(vectors=sum(x["vectors"] for x in arms),
        tests=sum(x["tests"] for x in arms),wasm=sum(x.get("wasm32",0) for x in arms),
        rejected=sum(len(x["rejected"]) for x in arms))
    assert report["totals"]["rejected"]==len(Path("oracle/mutations.tsv").read_text().splitlines())
    assert os.environ["K_PIN"]==report["compiler_pin"]
    assert Path(laser).stat().st_mtime_ns==built, "compiler changed during check"


def generated():
    original=(rust/"secrets/src/desktop.rs").read_text()
    private=work/"rust_slot.rs"
    private.write_text(original[original.index("#[derive(Serialize, Deserialize)]\nstruct ChecksummedSlot"):original.index("/// Journaled")])
    env=dict(os.environ,BINDING=str(work/"native/sec.rs"),RUST_SLOT=str(private),HELD_RS=str(work/"native/held.rs"),TRAIL_RS=str(work/"native/trail.rs"))
    run("cargo","rustc","--manifest-path",manifest,"--offline","--locked","--release",
        "--bin","generated","--","-Lnative="+str(work),"-lstatic=sec","-lstatic=trail","-lstatic=held",cwd=rust,env=env)
    result=json.loads(run(target/"release/generated"))
    assert result["iterations"]>=1_000_000
    result["entries"]=["name","app_name","named","target","prune","backup","next","slot","stamp","marker","populated","aside","line","slot_text","traversal","held_marker"]
    report["generated"]=result
    print("generated",result,flush=True)


def join(parts):
    return re.sub(r"^from [^\n]+\n","", "\n".join(Path(f+".lsrk").read_text() for f in parts),flags=re.M)


def laser_test(src,reject=False):
    v=json.loads(run(laser,"test",src,"--native-timeout-ms","3600000","--json",reject=reject))
    assert v["test_report_version"]==2 and v["entry_errors"]==0, v
    entry,=v["entries"]
    assert entry["path"]==str(src) and entry["status"]=="complete",entry
    assert entry["tests"] and all(t["status"] in ("passed","failed") for t in entry["tests"])
    assert v["ok"]!=reject and v["passed"]+v["failed"]==len(entry["tests"])
    return v


def replay(name,parts):
    global commands
    info=report["rung2"][name]={}
    commands=info["commands"]=[]
    stored=Path("oracle/"+name+"_vectors.lsrk")
    if name=="files":
        vectors=file_oracle.generate(rust,work,run)
        info["reference"]="Rust Unix file_oauth_store in cfg(test)"
    else:
        vectors=run(target/"release/vectors",rust/"secrets",name)
    (work/stored.name).write_text(vectors)
    assert stored.read_text()==vectors, f"Rust vectors changed for {name}"
    info["sha256"]=hashlib.sha256(vectors.encode()).hexdigest()
    cases=Path("oracle/"+name+"_cases.lsrk")
    tests=cases.read_text() if cases.exists() else ""
    if name=="files": tests+=Path("oracle/host_cases.lsrk").read_text()
    body=join(parts)
    src=work/(name+"_test.lsrk")
    src.write_text(body+"\n"+tests+"\n"+vectors)
    count=vectors.count("pub fn test_sec_")
    v=laser_test(src)

    assert count>0 and v["ok"] and v["passed"]==count+tests.count("pub fn test_sec_")
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    info.update(vectors=count,tests=v["passed"],arms=v["arms"],rejected=[])
    print(name,"passed on three arms", v["passed"],flush=True)
    mutated,jobs=batch.bundle(name,body,tests+"\n"+vectors)
    mut=work/(name+"_faults.lsrk")
    mut.write_text(mutated)
    failure=laser_test(mut,reject=True)
    (work/(name+"_faults.log")).write_text(json.dumps(failure))
    info["rejected"]=batch.verify(failure,jobs)
    print(name,"mutations rejected",len(jobs),flush=True)
    wasm=work/(name+".wasm")
    args=[laser,"build",src,"--target=wasm32","--lean","--release","-o",wasm]
    run(*args)
    n=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert n==v["passed"]
    info["wasm32"]=n


def inspect_join(body):
    names=re.findall(r"^(?:pub )?(?:fn|const|record|owner|sum) (\w+)",body,re.M)
    assert len(names)==len(set(names)), "duplicate K declarations"
    assert not re.search(r"\bf32\b|Slice\[i64\]|\.eq_at\(",body), "review new K use against silent findings"


def integration():
    log=report["rung3"]["commands"]=[]
    execute=partial(run,log=log)
    original_contract=execute("cargo","test","--manifest-path",manifest,
        "--offline","--locked","--release","--bin","vectors","--","contract::",cwd=rust)
    contracts=sorted(re.findall(r"^test (contract::.*?) [.]{3} ok$",original_contract,re.M))
    assert "contract::public_oauth_constructor" in contracts
    report["rung3"]["original_contracts"]=contracts
    root=prepare(rust,work)
    probe=root/"secrets/tests/sec_publication.rs"
    assert not (rust/"secrets/tests/sec_publication.rs").exists()
    probe.unlink(missing_ok=True)
    env,required=instrument(work,root)
    report["rung3"]["entry_controls"]=controls.check(root,work,env,execute)
    report["rung3"]["binding_controls"]=controls.all_entries(root,work,env,required,execute)
    print("entry controls",report["rung3"]["entry_controls"],flush=True)
    libdir=execute("rustc","--print","target-libdir","--target","wasm32-unknown-unknown").strip()
    if Path(libdir).is_dir():
        execute("cargo","check","--offline","--locked","-p","exact-secrets","--target","wasm32-unknown-unknown",cwd=rust)
        report["rung3"]["rust_wasm_check"]=True
    else:
        report["rung3"]["rust_wasm_check"]="not run, Rust target missing"
    args=["cargo","test","--offline","--locked","-p","exact-secrets","-p","exact-pkg-local-auth",
          "--features","desktop","--","--test-threads=4","--show-output"]
    # Each suite uses its own test binary and fresh temporary stores.
    # Run both while the disk is syncing the fixtures.
    def suite(label, tree):
        output=execute(*args,cwd=tree,env=env if tree==root else None)
        (work/(label+".log")).write_text(output)
        return output
    with ThreadPoolExecutor(max_workers=2) as pool:
        suites=[(label,pool.submit(suite,label,tree))
                for label,tree in [("original",rust),("adapted",root)]]
    reference=None
    for label,future in suites:
        output=future.result()
        cases,counts=inventory(output)
        passed=sorted(name for names,_ in cases.values() for name in names)
        if reference is None:
            reference=passed
        else:
            assert passed==reference, "test inventory changed"
        dependent=counts["exact_pkg_local_auth"]
        report["rung3"][label]=dict(exact_secrets=sum(counts.values())-dependent,
             exact_pkg_local_auth=dependent,binaries=counts,
             names_sha256=hashlib.sha256("\n".join(passed).encode()).hexdigest())
        print(label,counts,flush=True)
    try:
        probe.write_text(Path("oracle/publication.rs").read_text()+'\nmod contract {\n'+Path("oracle/contract.rs").read_text()+'\n}\n')
        output=execute("cargo","test","--offline","--locked","-p","exact-secrets",
            "--features","desktop","--test","sec_publication","--","--show-output",cwd=root,env=env)
        (work/"probes.log").write_text(output)
        extra,counts=inventory(output)
        assert "test publication ... ok" in output and "test contract::error_and_wait ... ok" in output
        assert all(f"test {case} ... ok" in output for case in contracts)
        report["rung3"]["additional_probes"]=counts
        cases.update(extra)
        report["rung3"]["skip_command"]="EXACT_K_SKIP=<binding> <test executable> --exact <case> --test-threads=1"
        report["rung3"]["alter_command"]="EXACT_K_ALTER=<binding> <test executable> --exact <case> --test-threads=1"
        skipped,altered=bypass(cases,required,root,env,work)
        report["rung3"].update(skip_rejected=skipped,alter_rejected=altered)
        print("successful answers altered and rejected",len(altered),flush=True)
        print("binding skips rejected",len(required),flush=True)
    finally:
        probe.unlink(missing_ok=True)
    report["rung3"]["matched_cases"]=len(reference)
    report["rung3"]["case_names"]=reference
    report["rung3"]["status"]=platform.system()+" partial overlay"

try:
    test()
except Exception as e:
    report["failure"]=str(e)
    raise
finally:
    if not bench: evidence.write_text(json.dumps(report,indent=2)+"\n")
