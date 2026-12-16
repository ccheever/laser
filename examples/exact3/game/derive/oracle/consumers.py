"""Extra full-count stage using the stock artifacts from the main run."""
from native import work,sp,json,Path,os,sys

def compare(short=False):
    cmd=json.loads((work/"rustc.json").read_text())
    if short: cmd+=["--cfg","short"]
    exe=work/"paths"
    sp.run(cmd+["oracle/paths.rs","--cfg","gdr_fragment_test","-L",work,"-lstatic=gdr","-o",exe],check=True)
    observations=sp.check_output([exe],text=True).strip().split()
    count,refused=map(int,observations)
    assert 0<refused<count and (short or count>=1000000)
    return dict(per_constructor=count,rectangle_refusals=refused)

def core(evidence):
    from adapter.overlay import environment,root,ref
    import re
    env=environment()
    env["CARGO_PKG_NAME"]="exact-game-core"
    tests=root/"game/core/tests"
    counts=evidence["rung3"]["counts"]
    commands=evidence["rung3"]["commands"]
    def run(name,cmd):
        text=sp.check_output(cmd,cwd=ref/"game",env=env,text=True)
        (work/(name+".log")).write_text(text)
        result=re.findall(r"test result: ok\. (\d+) passed",text)
        assert len(result)==1 and int(result[0])>0,text
        counts["core_"+name]=int(result[0])
        print(name,result[0],flush=True)
    case="development"
    assert (tests/"development.rs").read_bytes()==(ref/"game/core/tests/development.rs").read_bytes()
    cmd=["cargo","test","--offline","--locked","-p","exact-game-core","--test",case]
    commands.append(" ".join(cmd))
    run(case,cmd)
    # These two original modules normally share a much larger test binary.
    # Compile each whole file against the Cargo build above.
    target=work/"integrated/debug"
    libs=list(target.rglob("libexact_game_core-*.rlib"))
    assert len(libs)==1,libs
    args=["rustc","--edition=2021","--test","-Cdebug-assertions=yes","-Coverflow-checks=yes",
          "--extern",f"exact_game_core={libs[0]}","--extern",f"gdr={work}/libgdr.rlib"]
    for d in sorted({p.parent for p in target.rglob("lib*") if p.suffix in (".dylib",".rlib",".so")}|{work}):
        args+=["-L",f"dependency={d}"]
    for case in ("look_bake","look_rows"):
        commands.append("rustc --test game/core/tests/"+case+".rs (integrated core and gdr)")
        sp.run(args+[tests/(case+".rs"),"-o",work/case],env=env,check=True)
        run(case,[work/case,"--test-threads=2"])

if __name__=="__main__":
    if "short" in sys.argv:
        print(compare(True))
    else:
        evidence=json.loads((work/"main-evidence.json").read_text())
        assert os.environ["K_PIN"] in evidence["compiler"]
        assert os.environ["EXACT3_PIN"]==evidence["exact3"]
        evidence["rung2"]["commands"].append("python3 oracle/consumers.py")
        evidence["rung2"]["assets"]=compare()
        print(evidence["rung2"]["assets"])
        core(evidence)
        Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
