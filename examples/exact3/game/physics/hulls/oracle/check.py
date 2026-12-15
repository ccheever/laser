"""One isolated build per run. Only the scratch workspace gets the adapter."""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

here=Path.cwd()
cfg=json.loads(Path("oracle/config.json").read_text())
package="exact-game-"+cfg["name"]
# Only build products go into the scratch tree. The input checkout can be read-only.
work=Path(tempfile.mkdtemp(prefix=cfg["name"]+"-")).resolve()
print(work,flush=True)
os.environ["TMPDIR"]=str(work)
target=Path(os.environ.get("CARGO_TARGET_DIR",work/"target")).resolve()
os.environ["CARGO_TARGET_DIR"]=str(target)
os.environ.setdefault("LASER_CACHE_DIR",str(work/"laser-cache"))
laser=os.environ["LASER"]
bench=sys.argv[1:]==["bench"]
standalone=sys.argv[1:] in (["k-only"],["replay"])
if sys.argv[1:] not in ([],["quick"],["bench"],["k-only"],["replay"]):
    sys.exit("usage: ./check.sh [k-only|replay|quick|bench]")
tree=game=None
if not standalone:
    tree=Path(os.environ.get("RUST_TREE") or os.environ["EXACT3_BASE"]).resolve()
    game=tree/"game"
    target.mkdir(parents=True,exist_ok=True)

def compiler_commit():
    return os.environ.get("K_PIN") or os.environ["LASER_PIN"]

info=dict(package=package,compiler_pin=compiler_commit(),
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
          host=platform.platform(),rungs={},commands=[])
if not standalone: info["exact3_pin"]=os.environ["EXACT3_PIN"]

def verify_base():
    # A detached crate carries digests of the published snapshots. In the
    # source tree read the snapshots themselves, including any newer one.
    known=json.loads(Path("oracle/base.json").read_text())
    root=here.parents[2]/"base"/"snapshot"
    snapshots=sorted(root.glob("[0-9][0-9][0-9]"))
    files={str(f.relative_to("vendor")):f for f in Path("vendor/libm").rglob("*.lsrk")}
    if set(files)!=set(known): raise ValueError("unexpected base file inventory")
    info["base_snapshots"]={}
    for name,file in files.items():
        data=file.read_bytes()
        if snapshots:
            matches=[p.name for p in snapshots if (p/name).is_file() and (p/name).read_bytes()==data]
            newest=snapshots[-1].name
        else:
            digest=hashlib.sha256(data).hexdigest()
            matches=[version for version,h in known[name].items() if h==digest]
            newest=max(known[name])
        print(name,"matches base snapshots",matches,flush=True)
        if newest not in matches: raise ValueError(f"{name} differs from base {newest}")
        info["base_snapshots"][name]=matches

verify_base()

def clean(s):
    replacements=[(laser,"laser"),(str(target),"$CARGO_TARGET_DIR"),
                  (str(work),"$OUT"),(str(here),"$HERE")]
    if tree: replacements.append((str(tree),"$RUST_TREE"))
    for a,b in replacements: s=s.replace(a,b)
    return s

def run(*args,cwd=work,allow=False,env=None):
    args=list(map(str,args))
    print(clean(" ".join(args))[:100],flush=True)
    r=subprocess.run(args,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=clean(" ".join(args))
    (work/f'{len(info["commands"])}.log').write_text(r.stdout)
    info["commands"].append(dict(command=label,code=r.returncode))
    if env and "PORT_SKIP" in env: info["commands"][-1]["skipped"]=env["PORT_SKIP"]
    if env and "PORT_FAULT" in env: info["commands"][-1]["corrupted"]=env["PORT_FAULT"]
    if r.returncode and not allow:
        print(label,r.stdout[-3000:],flush=True)
        sys.exit(1)
    return r

def deps(code):
    # Include the transitive closure of vendored functions, in declaration order.
    # This leaves game-math's shader expansion out of the portable library.
    chunks=[]
    for f in sorted(Path('vendor').glob('*/*.lsrk')):
        chunks.extend(re.split(r'(?m)(?=^(?:@export_abi|(?:pub )?fn |const |record ))',f.read_text().replace('@export_abi\n','')))
    needed=set(re.findall(r'\b\w+(?=\()',code))
    bodies={m[1]:c for c in chunks if (m:=re.match(r'(?:pub )?fn (\w+)',c))}
    while True:
        extra=set(re.findall(r'\b\w+(?=\()', '\n'.join(bodies.get(k,'') for k in needed)))-needed
        if not extra: break
        needed.update(extra)
    assert not [k for k in needed if k.startswith("gm_") and k not in bodies]
    return '\n'.join(c for c in chunks if not (m:=re.match(r'(?:pub )?fn (\w+)',c)) or m[1] in needed)+'\n'+code

def check_join(text):
    # Duplicate constants can silently replace the first definition.
    seen=set()
    for name in re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',text):
        if name in seen: raise ValueError(f"duplicate joined declaration: {name}")
        seen.add(name)
    return len(seen)

def wasm_replay(tests, allow=False):
    check_join(tests)
    (work/"suite.lsrk").write_text(tests)
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm","--wasm-ld-arg","-zstack-size=2097152")
    names=re.findall(r"pub fn test_(\w+)",tests)
    assert names
    return run("node",here/"oracle/wasm.mjs",*["laser_test_"+t for t in names],allow=allow)

def build():
    code="\n".join(Path(f).read_text() for f in Path("modules").read_text().split())+"\n"
    code=deps(code)
    info["unique_declarations"]=check_join(code)
    if "replay" in sys.argv:
        wasm_replay(code+Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/vectors.txt").read_text())
        shutil.rmtree(work)
        sys.exit(0)
    if not standalone:
        info["rustc"]=run("rustc","--version",cwd=game).stdout.strip()
        if info["rustc"].split()[1]!="1.100.1": sys.exit("expected the Rust reference toolchain 1.100.1")
    info["source_sha256"]=hashlib.sha256(code.encode()).hexdigest()
    (work/"port.lsrk").write_text(code)
    lean={}
    for t in ["native64","wasm32"]:
        v=json.loads(run(laser,"verify","port.lsrk","--lean","--target="+t,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4"
        n=v["lean_approved_sites"]
        lean[t]=dict(approved=n,residual=v["lean_total_sites"]-n)
    run(laser,"build","port.lsrk","--release","--lean","--emit-abi","abi")
    run(os.environ.get("CC","clang"),"-O3","-std=c11","-ffp-contract=off","-c","abi/port.c","-o","port.o")
    run(os.environ.get("AR","ar"),"rcs","libport.a","port.o")
    run(laser,"build","port.lsrk","--release","--lean","--target=wasm32","-o","port.wasm")
    info["rungs"][1]=lean
    os.environ["PORT_ABI"]=str(work/"abi/port.rs")
    if standalone:
        tests=code+Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/vectors.txt").read_text()
        groups=re.findall(r"pub fn test_(\w+)",tests)
        check_join(tests)
        (work/"suite.lsrk").write_text(tests)
        report=run(laser,"test","suite.lsrk","--pilot-fuel","200000000").stdout
        assert groups and f"{len(groups)}/{len(groups)} passed" in report,report
        wasm_replay(tests)
        info["standalone_groups"]=len(groups)
        (work/"k-only.json").write_text(json.dumps(info,indent=2)+"\n")
        print(f"{len(groups)} groups on three arms and Wasm, no Rust tree")
        sys.exit(0)
    return code

result_faults={}

def probe_bindings():
    # Only the vector observers use this scratch copy of the Rust bindings.
    # Record completed calls, not entry to Rust. The Cargo overlay and the K
    # library are untouched. A negative control returns a default before FFI.
    source=(work/"abi/port.rs").read_text()
    for name in cfg["calls"]:
        pattern=rf"(?m)^(pub fn {name}\(.*?\) -> Result<.*? \{{\n)(.*?)(^\}})"
        def guard(m):
            before=f'''    if std::env::var("PORT_SKIP").as_deref()==Ok("{name}") {{
        return Ok(Default::default());
    }}
'''
            after=f'''    static HIT: std::sync::Once=std::sync::Once::new();
    HIT.call_once(|| {{
        if let Some(dir)=std::env::var_os("PORT_HITS") {{
            std::fs::write(std::path::Path::new(&dir).join("{name}"), b"").unwrap();
        }}
    }});
'''
            if name in result_faults:
                after+=f'    if std::env::var("PORT_FAULT").as_deref()==Ok("{name}") {{ {result_faults[name]} }}\n'
            body=m[2]
            assert body.count("    Ok(out_ret)")==1, name
            return m[1]+before+body.replace("    Ok(out_ret)",after+"    Ok(out_ret)")+m[3]
        source,n=re.subn(pattern,guard,source,flags=re.S)
        assert n==1,name
    probe=work/"observer.rs"
    probe.write_text(source)
    os.environ["PORT_ABI"]=str(probe)

def check_calls():
    # A hit alone cannot tell us whether the caller used the answer.
    seen={}
    answers={}
    for binary in cfg["observers"]:
        hits=work/("hits-"+Path(binary).name)
        hits.mkdir()
        answers[binary]=run(*binary.split(),env=dict(os.environ,PORT_HITS=str(hits))).stdout
        for path in hits.iterdir(): seen.setdefault(path.name,binary)
    missing=set(cfg["calls"])-seen.keys()
    if missing: raise ValueError(f"adapter skipped K calls: {sorted(missing)}")

    def experiment(name,mode,binary):
        hits=work/(mode+"-"+name)
        hits.mkdir()
        env=dict(os.environ,PORT_HITS=str(hits))
        env[mode]=name
        r=run(*binary.split(),allow=True,env=env)
        assert (hits/name).exists()==(mode=="PORT_FAULT"),name
        if r.returncode: return "exit"
        if r.stdout!=answers[binary]: return "output"
        return "unchanged"

    controls={}
    for name in cfg["calls"]:
        binary=seen[name]
        controls[name]=experiment(name,"PORT_SKIP",binary)
        if controls[name]=="unchanged" and name not in cfg.get("neutral",{}):
            raise ValueError(f"adapter result unused: {name} in {binary}")
    info["adapter_controls"]=controls
    unchanged=[name for name,result in controls.items() if result=="unchanged"]
    print("Observable default substitutions",len(controls)-len(unchanged),
          "of",len(controls),"unchanged",unchanged,flush=True)
    # Mutate results *after* successful calls, leaving their hit markers.
    faults={}
    for name in result_faults:
        binary=seen[name]
        faults[name]=experiment(name,"PORT_FAULT",binary)
        if faults[name]=="unchanged":
            raise ValueError(f"adapter discarded K result: {name} in {binary}")
    info["result_faults"]=faults


def oracle():
    os.environ["CARGO_PKG_NAME"]=package
    names=[package]+cfg["libs"]
    flags=["--release"] if bench else []
    result=run("cargo","build","--message-format=json","--offline","--locked",*flags,*sum((["-p",p] for p in names),[]),cwd=game)
    messages=[json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]
    artifacts=[m for m in messages if m.get("reason")=="compiler-artifact"]
    dirs={Path(f).resolve().parent for m in artifacts for f in m["filenames"]}
    args=["rustc","--edition=2021","-Awarnings"]+["-Ldependency="+str(d) for d in sorted(dirs)]
    def rlib(name):
        files={f for m in artifacts if m["target"]["name"]==name
               for f in m["filenames"] if f.endswith(".rlib")}
        if len(files)!=1: raise ValueError(f"{name} expected one Cargo library, got {files}")
        return files.pop()
    for package_name in names:
        name=package_name.replace("-","_")
        args+=["--extern",name+"="+rlib(name)]
    os.environ["GAME_SRC"]=str(game)
    if bench:
        args+=["-O","-C","overflow-checks=yes"]
        args+=["-Lnative="+str(work),"-lstatic=port"]
    if not bench and Path("oracle/adapter/lib.rs").exists():
        probe_bindings()
        # Compile the exact same vector producer with the facade substituted.
        alias=package.replace("-","_")
        facade=work/("lib"+alias+".rlib")
        kargs=[a for a in args if not a.startswith(alias+"=")]
        idx=args.index(next(a for a in args if a.startswith(alias+"=")))
        del kargs[idx-1]
        # Independently observe Rust linked to libm on every scalar input.
        libm_file=rlib("libm")
        second=work/"libm_oracle"
        second.mkdir()
        src=game/cfg["dir"]/"src"
        (second/"lib.rs").write_text((src/"lib.rs").read_text()+"\npub mod math;\n")
        shutil.copy(here/"oracle/math.rs",second/"math.rs")
        body=(src/"hulls.rs").read_text()
        for arg in ("offset","normal[a]","normal[b]"):
            assert body.count(arg+".abs()")==1
            body=body.replace(arg+".abs()",f"crate::math::fabs({arg})")
        assert body.count("dot(n, n).sqrt()")==1
        (second/"hulls.rs").write_text(body.replace("dot(n, n).sqrt()","crate::math::sqrt(dot(n, n))"))
        probe=second/facade.name
        # Keep the generated FFI in its own crate. The observer retains
        # the Rust library's forbid(unsafe_code).
        bindings=second/"libhu_bindings.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name","hu_bindings",
            work/"abi/port.rs","-o",bindings,cwd=game)
        run(*kargs,"--extern","hu_bindings="+str(bindings),"--extern","libm="+libm_file,
            "--crate-type=rlib","--crate-name",alias,
            second/"lib.rs","-o",probe,cwd=game)
        run(*kargs,"-Ldependency="+str(second),"--extern",alias+"="+str(probe),"-Lnative="+str(work),"-lstatic=port",
            "--cfg","hull_libm",here/"oracle/vectors.rs","-o",work/"libm_answers",cwd=game)
        run(*kargs,"--crate-type=rlib","--crate-name",alias,here/"oracle/adapter/lib.rs","-o",facade,cwd=game)
        kargs+=["--extern",alias+"="+str(facade),"-Lnative="+str(work),"-lstatic=port"]
        run(*kargs,here/"oracle/vectors.rs","-o",work/"through",cwd=game)
        os.environ["PORT_ABI"]=str(work/"abi/port.rs")
    run(*args,here/"oracle"/("bench.rs" if bench else "vectors.rs"),"-o",work/"record",cwd=game)

def trace_entries(groups):
    # A separate diagnostic build. Never instrument the library used by Rust
    # or the release, sanitizer, Pilot and Wasm comparisons.
    names=[]
    for f in Path("modules").read_text().split():
        names.extend(re.findall(r"(?m)^(?:pub )?fn (\w+)\(",Path(f).read_text()))
    run(laser,"build","suite.lsrk","--release","--lean","--emit-abi","trace")
    src=(work/"trace/suite.c").read_text()
    for i,name in enumerate(names):
        pat=rf"(?m)^((?:static )?uint32_t laser_{name}\([^;\n]+\) \{{)$"
        src,n=re.subn(pat,rf"\1\n    entered[{i}]=1;",src)
        assert n==1, name
    body=[f"static unsigned char entered[{len(names)}];",src,"#include <stdio.h>",
          "int main(void) { bool answer=false;"]
    for test in groups:
        body.append(f"if (laser_test_{test}(&answer) || !answer) return 1;")
    for i,name in enumerate(names):
        body.append(f'if (entered[{i}]) puts("{name}");')
    body.append("return 0; }")
    (work/"trace/count.c").write_text("\n".join(body))
    run(os.environ.get("CC","clang"),"-O0","-std=c11","-ffp-contract=off","trace/count.c","-lm","-o","count")
    hits=run("./count").stdout.splitlines()
    assert hits==names, sorted(set(names)-set(hits))
    info["runtime_entries"]=hits
    print(f"Entered {len(hits)} implementation functions",flush=True)

def replay(code):
    data=run("./record").stdout
    assert data.strip()
    alternate=run("./libm_answers").stdout
    histogram={"sqrt":{},"fabs":{}}
    for name,gap,count in re.findall(r"(?m)^// math (sqrt|fabs) (\d+) (\d+)$",alternate):
        histogram[name][gap]=int(count)
    assert all(histogram.values())
    info["math_ulp_vs_platform"]={name:dict(inputs=sum(h.values()),different=sum(h.values())-h.get("0",0),
        ulp_histogram=h,k_vs_libm_differences=0) for name,h in histogram.items()}
    assert alternate.split("// math ",1)[0]==data, "stock vs libm hull transcript mismatch"
    if (work/"through").exists():
        observed=run("./through").stdout
        if data!=observed:
            (work/"expected").write_text(data)
            (work/"observed").write_text(observed)
            raise ValueError("adapter vector mismatch, compare expected and observed")
        info["adapter_vectors_equal"]=True
    check_calls()
    committed=Path("oracle/vectors.txt")
    (work/"vectors.txt").write_text(data)
    assert committed.read_text()==data, "stock answers changed"
    tests=code+Path("oracle/replay.lsrk").read_text()+"\n"+data
    info["unique_suite_declarations"]=check_join(tests)
    groups=re.findall(r"pub fn test_(\w+)",tests)
    assert groups and len(set(groups))==len(groups)
    (work/"suite.lsrk").write_text(tests)
    msg=run(laser,"test","suite.lsrk","--pilot-fuel","200000000").stdout
    assert f"{len(groups)}/{len(groups)} passed" in msg,msg
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm","--wasm-ld-arg","-zstack-size=2097152")
    run("node",here/"oracle/wasm.mjs",*["laser_test_"+t for t in groups])
    trace_entries(groups)
    killed=[]
    for line in ([] if "quick" in sys.argv else Path("oracle/mutations.tsv").read_text().splitlines()):
        tag,a,b=line.split("\t")
        assert code.count(a)==1,a
        m=wasm_replay(tests.replace(a,b,1),allow=True)
        assert m.returncode and ("AssertionError" in m.stdout or "RuntimeError" in m.stdout),(tag,m.stdout[-800:])
        killed.append(tag)
    info["rungs"][2]=dict(vectors=groups,three_arm=len(groups),wasm=len(groups),rejected=killed,
        sha256=hashlib.sha256(data.encode()).hexdigest())

def cargo_tests(root,pkg,*flags):
    r=run("cargo","test","--offline","--locked","--no-fail-fast","-p",pkg,*flags,cwd=root,allow=True)
    counts=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",r.stdout)
    result=dict(zip(["passed","failed","ignored"],[sum(map(int,col)) for col in zip(*counts)]))
    if r.returncode or not counts:
        result["error"]=clean(r.stdout[-2000:])
    print(pkg,result,flush=True)
    return result

def integrated():
    info["stock"]=cargo_tests(game,package)
    assert Path("oracle/adapter/lib.rs").is_file()
    root=work/"copy"
    root.mkdir()
    for path in tree.iterdir():
        if path.name=="game":
            shutil.copytree(path,root/path.name,symlinks=True,ignore=shutil.ignore_patterns("target"))
        elif path.name not in (".git","target"):
            (root/path.name).symlink_to(path)

    crate=root/"game"/cfg["dir"]
    src=crate/"src"
    shutil.copytree(here/"oracle/adapter",src,dirs_exist_ok=True)
    for filename, marker in cfg.get("unit_tests",{}).items():
        body=(game/cfg["dir"]/"src"/filename).read_text()
        with (src/filename).open("a") as out:
            out.write("\n"+body[body.index(marker):])

    (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("PORT_DIR"));println!("cargo:rustc-link-lib=static=port");}')
    os.environ["PORT_DIR"]=str(work)
    info["rungs"][3]={pkg:cargo_tests(root/"game",pkg) for pkg in (package,cfg["dependent"])}

    info["rungs"][3]["work"]=cargo_tests(root/"game",package,"--lib","--","--ignored")
def measure():
    # Fork from a tiny native process. A fork from Python can include its
    # interpreter's high-water mark in the child's peak even after exec.
    (work/"measure.c").write_text(r"""
#include <stdio.h>
#include <unistd.h>
#include <sys/resource.h>
#include <sys/wait.h>

int main(int argc, char **argv) {
    if (argc != 2) return 1;
    pid_t pid = fork();
    if (pid < 0) return 1;
    if (pid == 0) {
        execl("./record", "record", argv[1], (char *)0);
        _exit(127);
    }
    int status;
    struct rusage usage;
    if (wait4(pid, &status, 0, &usage) != pid || !WIFEXITED(status) || WEXITSTATUS(status)) return 1;
    long peak = usage.ru_maxrss;
#ifdef __APPLE__
    peak = (peak + 1023) / 1024;
#endif
    printf("%ld\n", peak);
    return 0;
}
""")
    run(os.environ.get("CC","clang"),"-O2","measure.c","-o","measure")
    rows=["pair,engine,ns,checksum,peak_rss_kib"]
    for i in range(6):
        checks=[]
        for side in (["Rust","K"] if i%2 else ["K","Rust"]):
            ns,h,rss=run("./measure",side).stdout.split()
            assert int(rss)>0
            rows.append(f"{i},{side},{ns},{h},{rss}")
            checks.append(h)
        assert checks[0]==checks[1]
    print("\n".join(rows))
    (work/"bench.csv").write_text("\n".join(rows)+"\n")

source=build()
oracle()
if bench:
    measure()
else:
    replay(source)
    if "quick" not in sys.argv: integrated()
    print(info["rungs"],flush=True)
    if "quick" in sys.argv: sys.exit(0)
    assert info["compiler_pin"]==compiler_commit()
    assert info["compiler_sha256"]==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    (work/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
    print("Evidence written to",work/"evidence.json",flush=True)
    sys.exit(int("error" in info["stock"] or any("error" in v for v in info["rungs"].get(3,{}).values())))
