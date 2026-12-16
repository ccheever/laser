"""One isolated build per run. Only the scratch workspace gets the adapter."""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from results import suite, parity, regression
from runtime import instrument, observe, controls, hits

os.environ["CARGO_PROFILE_RELEASE_LTO"]="false"
here=Path.cwd()
cfg=json.loads(Path("oracle/config.json").read_text())
package="exact-game-"+cfg["name"]
if "CARGO_TARGET_DIR" not in os.environ:
    scratch=Path(tempfile.mkdtemp(prefix="exact3-"))
    os.environ["CARGO_TARGET_DIR"]=str(scratch/"target")
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
os.environ.setdefault("LASER_CACHE_DIR",str(target.parent/"laser-cache"))
target.mkdir(parents=True,exist_ok=True)
work=Path(tempfile.mkdtemp(dir=target.parent,prefix=cfg["name"]+"-"))
print(work,flush=True)
os.environ["TMPDIR"]=str(work)
if sys.argv[1:] not in ([],["bench"],["--k-only"]):
    sys.exit("usage: ./check.sh [bench|--k-only]")
if not __debug__: sys.exit("assertions are required")
only=sys.argv[1:]==["--k-only"]
if only:
    tree=work
elif "RUST_TREE" in os.environ:
    tree=Path(os.environ["RUST_TREE"]).resolve()
else:
    tree=work/"reference"
    shutil.copytree(os.environ["EXACT3_BASE"],tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
game=tree/"game"
laser=os.environ["LASER"]
bench=sys.argv[1:]==["bench"]
pin=Path(os.environ.get("LASER_PIN_FILE",Path(os.environ.get("KPORT","."))/"compiler-pin"))
info=dict(package=package,
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
          host=platform.platform(),rungs={},commands=[])
if not only and (here/"oracle/audio.py").exists() and sys.platform=="linux":
    from audio import audio
    audio(target.parent/"alsa")

def clean(s):
    for a,b in [(str(pin),"$LASER_PIN_FILE"),(str(Path(os.environ.get("KPORT","."))/"exact3-pin"),"$KPORT/exact3-pin"),(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR"),(laser,"laser"),(str(work),"$OUT"),(str(tree),"$RUST_TREE"),(str(here),"$HERE"),(str(target),"$CARGO_TARGET_DIR")]:
        s=s.replace(a,b)
    return s

def run(*args,cwd=work,allow=False):
    args=list(map(str,args))
    r=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=clean(" ".join(args))
    (work/f'{len(info["commands"])}.log').write_text(r.stdout)
    info["commands"].append(dict(command=label,code=r.returncode))
    if r.returncode and not allow:
        print(label,r.stdout if args[0]=="./generated" else r.stdout[-3000:],flush=True)
        sys.exit(1)
    return r

def revisions():
    if os.getenv("K_PIN") or os.getenv("LASER_PIN"):
        info["compiler_pin"]=os.getenv("K_PIN") or os.getenv("LASER_PIN")
    elif pin.exists():
        info["compiler_pin"]=run("cat",pin).stdout.strip()
    else:
        info["compiler_pin"]=run("git","rev-parse","HEAD",cwd=Path(laser).resolve().parents[2]).stdout.strip()
    assert re.fullmatch("[0-9a-f]{40}",info["compiler_pin"])
    if pin.exists():
        assert run("cat",pin).stdout.strip()==info["compiler_pin"]
    info["rustc"]=run("rustc","--version",cwd=game).stdout.strip()
    version=os.environ.get("RUSTUP_TOOLCHAIN")
    if version: assert info["rustc"].split()[1]==version.split("-")[0]
    reference=Path(os.environ.get("KPORT","."))/"exact3-pin"
    info["exact3_pin"]=(run("cat",reference).stdout.strip() if reference.exists()
                        else os.environ.get("EXACT3_PIN") or run("git","rev-parse","HEAD",cwd=tree).stdout.strip())
    assert re.fullmatch("[0-9a-f]{40}",info["exact3_pin"])

def providers():
    exact=next(p for p in here.parents if p.name=="exact3")
    snapshot=exact/"base/snapshot"
    newest=max(p.name for p in snapshot.iterdir() if p.is_dir() and p.name.isdigit())
    checked={}
    for file in sorted(Path("vendor/base").rglob("*.lsrk")):
        matches=[p.name for p in sorted(snapshot.iterdir()) if (p/file.name).is_file()
                 and (p/file.name).read_bytes()==file.read_bytes()]
        print(file,"matches base",matches,flush=True)
        assert newest in matches, (file,newest)
        checked[str(file)]=matches
    assert checked
    for file in sorted(Path("vendor/math").glob("*.lsrk")):
        src=exact/"game/math"/("shaders" if file.name=="definitions.lsrk" else "")/file.name
        assert src.read_bytes()==file.read_bytes(),file
        checked[str(file)]=str(src.relative_to(exact))
    info["providers"]=checked

def build():
    providers()
    code="\n".join(Path(f).read_text() for f in Path("modules").read_text().split())+"\n"
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",code,re.M)
    assert len(set(names))==len(names), "duplicate declarations in joined K"
    info["source_sha256"]=hashlib.sha256(code.encode()).hexdigest()
    (work/"port.lsrk").write_text(code)
    lean={}
    for t in ["native64","wasm32"]:
        v=json.loads(run(laser,"verify","port.lsrk","--lean","--target="+t,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4"
        n=v["lean_approved_sites"]
        lean[t]=dict(approved=n,residual=v["lean_total_sites"]-n)
    run(laser,"build","port.lsrk","--release","--lean","--emit-abi","abi")
    run("clang","-O3","-std=c11","-ffp-contract=off","-c","abi/port.c","-o","port.o")
    run("llvm-ar" if shutil.which("llvm-ar") else "ar","rcs","libport.a","port.o")
    run(laser,"build","port.lsrk","--release","--lean","--target=wasm32","-o","port.wasm")
    info["rungs"][1]=lean
    os.environ["PORT_ABI"]=str(work/"abi/port.rs")
    return code

def oracle():
    test=(game/"os-text/tests/os_glyphs.rs").read_text().split("#[test]")[0]
    mock=work/"mock.rs"
    mock.write_text(test[test.index("use exact_game_host"):]+"pub fn bridge()->impl OsTextBridge{MockAndroidBridge::new()}")
    os.environ["GLYPHS"]=str(mock)
    src=(game/"os-text/src/wasm_ffi.rs").read_text()
    packet=work/"packet.rs"
    packet.write_text("use std::sync::Mutex;"+src[src.index("const INITIAL"):src.index('#[cfg(target_arch',src.index("fn read_packet"))]+"""
    pub fn probe(a:u32,b:u32)->(u32,u32){
        let mut calls=0;
        let result=WebOsTextBridge::new().call_into_scratch(|_|{calls+=1;if calls==1{a}else{b}});
        (result.map_or(0,|v|v.len() as u32),calls)
    }""")
    os.environ["SCRATCH_BRIDGE"]=str(packet)
    names=[package]+cfg["libs"]
    flags=["--release"] if bench else []
    result=run("cargo","build","--message-format=json","--offline","--locked",*flags,*sum((["-p",p] for p in names),[]),cwd=game)
    artifacts={}
    for line in result.stdout.splitlines():
        if line.startswith("{"):
            message=json.loads(line)
            if message.get("reason")=="compiler-artifact":
                for filename in message["filenames"]:
                    if filename.endswith(".rlib"):
                        artifacts[message["target"]["name"]]=filename
    dirs={Path(f).resolve().parent for line in result.stdout.splitlines() if line.startswith("{")
          for f in json.loads(line).get("filenames",[])}
    args=["rustc","--edition=2021"]+["-Ldependency="+str(d) for d in sorted(dirs)]
    for p in names:
        name=p.replace("-","_")
        args+=["--extern",name+"="+artifacts[name]]
    os.environ["GAME_SRC"]=str(game)
    if not bench and (here/"oracle/generated.rs").exists():
        shutil.copytree(here/"oracle/adapter", work/"adapter")
        shutil.copyfile(here/"oracle/generated.rs",work/"generated.rs")
        run(*args,work/"generated.rs","-O","-C","debug-assertions=yes","-C","overflow-checks=yes",
            "-C","link-arg="+str(work/"port.o"),"-o",work/"generated",cwd=game)
        info["generated"]=json.loads(run("./generated").stdout)
        assert info["generated"] and min(info["generated"].values())>=1000000
        print("Generated comparisons:",info["generated"],flush=True)
        from apple import probe
        probe(run,here,work,game,args+["--extern","exact_gpu_device="+artifacts["exact_gpu_device"]],info)
    if bench:
        args+=["-O","-C","overflow-checks=yes","-C","link-arg="+str(work/"port.o")]
    run(*args,here/"oracle"/("bench.rs" if bench else "vectors.rs"),"-o",work/"record",cwd=game)

def replay(code):
    data=run("./record").stdout
    data+=(work/"apple.txt").read_text()
    assert data.strip()
    assert Path("oracle/vectors.txt").read_text()==data, "stock answers differ from committed vectors"
    tests=code+Path("oracle/replay.lsrk").read_text()+Path("oracle/apple_replay.lsrk").read_text()+"\n"
    groups={}
    for row in data.splitlines():
        tag,count,encoded=row.split()
        assert tag not in groups
        groups[tag]=int(count)
        literal="".join(f"\\x{b:02x}" for b in bytes.fromhex(encoded))
        tests+=f'\n@export_abi\npub fn test_{tag}() -> bool:\n\treturn replay_{tag}(b"{literal}")\n'
    (work/"suite.lsrk").write_text(tests)
    msg=run(laser,"test","suite.lsrk").stdout
    assert f"{len(groups)}/{len(groups)} passed" in msg,msg
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
    run("node",here/"oracle/wasm.mjs",*["laser_test_"+t for t in groups])
    from sweeps import check
    info["sweeps"]=check(info["compiler_pin"])
    from sweeps import fixed
    receipt=fixed(info["compiler_pin"])
    if receipt is None:
        # The checked, unoptimized Wasm build is cheaper than three test
        # engines per fault. Require identical baseline inputs to pass first.
        def fast():
            run(laser,"build","mutant.lsrk","--dev","--lean","--target=wasm32",
                "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
            return run("node",here/"oracle/wasm.mjs",*["laser_test_"+t for t in groups],allow=True)
        (work/"mutant.lsrk").write_text(tests)
        assert fast().returncode==0
        killed=[]
        for line in Path("oracle/mutations.tsv").read_text().splitlines():
            tag,a,b=line.split("\t")
            assert code.count(a)==1,a
            (work/"mutant.lsrk").write_text(tests.replace(a,b,1))
            m=fast()
            if m.returncode:
                assert "AssertionError" in m.stdout and "laser_test_" in m.stdout,(tag,m.stdout[-800:])
            else:
                m=run(laser,"test","mutant.lsrk",allow=True)
                assert m.returncode and "FAIL test_" in m.stdout,(tag,m.stdout[-800:])
            killed.append(tag)
        from sweeps import receipt_for
        receipt=receipt_for(info["compiler_pin"],killed,"Wasm then three arms")
        (work/"fixed.json").write_text(json.dumps(receipt,indent=2)+"\n")
        receipt["cached"]=False
    else:
        receipt["cached"]=True
        killed=receipt["rejected"]
    info["fixed"]=receipt
    info["rungs"][2]=dict(vectors=groups,three_arm=len(groups),wasm=len(groups),rejected=killed,
        sha256=hashlib.sha256(data.encode()).hexdigest())

binaries={}
def cargo_tests(root,pkg,trace=False):
    r=run("cargo","test","--no-fail-fast","--offline","--locked","-p",pkg,cwd=root,allow=True)
    phase="overlay" if trace else "stock"
    try:
        result=suite(r.stdout,r.returncode)
    except ValueError as exc:
        # Keep the complete diagnostic, including the first build error if
        # --no-fail-fast continued to run other targets afterwards.
        failure=dict(phase=phase,package=pkg,**info["commands"][-1],diagnostic=clean(r.stdout))
        info["cargo_failure"]=failure
        (work/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
        sys.exit(f"{phase} {pkg}: {exc} (exit {r.returncode})\n{failure['command']}\n{failure['diagnostic']}")
    if trace:
        observe(r.stdout, root/(cfg["dir"] if pkg==package else cfg["dependent_dir"]), binaries)
    else:
        assert not hits(r.stdout), "the Rust control called K"
    if result["failed"]:
        result["error"]=clean(r.stdout)[-2000:]
    print(pkg,result,flush=True)
    return result

def integrated():
    regression()
    info["platform_skips"]=([] if sys.platform=="darwin" else ["Real CoreText and CoreGraphics","Metal painter submission and readback"])
    info["stock"]=cargo_tests(game,package)
    info["stock_dependent"]=cargo_tests(game,cfg["dependent"])
    instrument(work,cfg["entries"],challenge=True)
    root=work/"copy"
    shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    crate=root/"game"/cfg["dir"]
    src=crate/"src"
    shutil.copytree(here/"oracle/adapter",src,dirs_exist_ok=True)
    (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("PORT_DIR"));println!("cargo:rustc-link-lib=static=port");}')
    os.environ["PORT_DIR"]=str(work)
    info["rungs"][3]={pkg:cargo_tests(root/"game",pkg,True) for pkg in (package,cfg["dependent"])}
    for label,pkg in [("stock",package),("stock_dependent",cfg["dependent"])]:
        overlay=info["rungs"][3][pkg]
        if not parity(info[label],overlay):
            (work/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
            sys.exit(f"{pkg} test mismatch\nstock {info[label]}\noverlay {overlay}")
    info["integration_calls"]=sorted(binaries)
    probe=here/"oracle/extra.rs"
    if probe.exists():
        shutil.copyfile(probe,crate/"tests/port_extra.rs")
        result=run("cargo","test","--offline","--locked","-p",package,"--test","port_extra",cwd=root/"game")
        observe(result.stdout,crate,binaries)
        info["supplemental_calls"]=sorted(set(binaries)-set(info["integration_calls"]))
    info["refused_skips"]=controls(run,cfg["entries"],binaries)
    print("Refused skipped K calls:",len(info["refused_skips"]),flush=True)
    from answers import answers
    info["refused_stock_answers"]=answers(run,game,root/"game",cfg,package)

def measure():
    rows=["pair,engine,ns,checksum,peak_rss_kib"]
    for i in range(6):
        checks=[]
        for side in (["Rust","K"] if i%2 else ["K","Rust"]):
            line=run("python3","-B",here/"oracle/rss.py","./record",side).stdout
            ns,h,rss=line.split()
            rows.append(f"{i},{side},{ns},{h},{rss}")
            checks.append(h)
        assert checks[0]==checks[1]
    print("\n".join(rows))
    (work/"bench.csv").write_text("\n".join(rows)+"\n")

if only:
    build()
    print(json.dumps(info["rungs"]))
    sys.exit(0)
revisions()
source=build()
oracle()
if bench:
    measure()
else:
    replay(source)
    integrated()
    print(info["rungs"],flush=True)
    if pin.exists():
        assert run("cat",pin).stdout.strip()==info["compiler_pin"], "compiler changed during build"
    assert info["compiler_sha256"]==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    (work/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
    print("Stock and overlay counts and named failures agree",flush=True)
