name="pictures"
workspace="game"
packages=["exact-game-native-pictures"]
vendors={"native/display":"game/native/display"}
def prefix(read): return read("native/display")
workload="RGBA mismatch box"
iterations=10000
tests=[]
seeds=[("a.len!=b.len","a.len==b.len"),("d.count+=1","d.count+=2"),("d.first=first-1","d.first=first"),
       ("d.largest=delta","d.largest=0"),("site==0","site==1"),("losses>=limit","losses>limit"),("during==1","during==2")]
def prepare_source(root,work,env):
    src=root/"game/native/pictures/tests"
    raw=(src/"window_loss/schedules.rs").read_text()
    (work/"schedule.rs").write_text(raw[raw.index("#[derive"):raw.index("type Record =")])
    env["TINY_SCHEDULE"]=str(work/"schedule.rs")
    diff=root/"game/native/tests/pictures/mod.rs"
    (work/"picture.rs").write_text(diff.read_text().split("#![allow(dead_code)]")[1])
    env["TINY_PICTURE_SRC"]=str(work/"picture.rs")
def stock(g,libs):
    generated(g,1000000)
    g["rustc"]("oracle/adapter/probe.rs",g["work"]/"probe",link=True)
    assert g["run"](g["work"]/"probe")==g["stock"]
    g["counts"]["support_comparison"]=1
    screen=(g["root"]/"game/native/src/vulkan/screen.rs").read_text()
    decls=screen[screen.index("const RETRY_SPACING"):screen.index("#[derive",screen.index("impl SurfaceLoss"))]
    method=screen[screen.index("    fn renewal_due("):screen.index("    fn renew(")]
    src=g["work"]/"renewal.rs"
    src.write_text(decls+"impl Screen {"+method+"}")
    g["env"]["TINY_RENEW"]=str(src)
    g["rustc"]("oracle/adapter/renew.rs",g["work"]/"renew",link=True)
    g["counts"]["renewal_comparisons"]=int(g["run"](g["work"]/"renew"))
    # Probe availability without attempting a download.
    import subprocess, sys, os
    if sys.platform=="darwin" and not os.environ.get("EXACT_METAL_TOOLCHAIN"):
        cmd=["xcrun","--sdk","macosx","metal","--version"]
        result=subprocess.run(cmd,text=True,capture_output=True)
        g["evidence"]["commands"].append([" ".join(cmd),result.returncode])
        if result.returncode and "missing Metal Toolchain" in result.stderr:
            g["evidence"]["platform"]=result.stderr.strip()
            both=(g["root"]/"game/native/pictures/tests/both.rs").read_text()
            source=g["work"]/"isolation.rs"
            source.write_text("use std::path::PathBuf;\n"+both[both.index("fn own("):both.index("/// A game's window")])
            g["rustc"](source,g["work"]/"isolation",flags=["--test"])
            g["tests"]("directory tests extracted from both.rs",g["run"](g["work"]/"isolation"))
            print("Unavailable: native pictures.",result.stderr)
            return
    g["tests"]("stock native pictures",g["cargo"]("test",["exact-game-native-pictures"],"--tests"))

def generated(g, n):
    results={}
    for checked,debug in [("yes","no"),("no","yes")]:
        exe=g["work"]/"generated"
        g["env"]["N"]=str(n)
        g["rustc"]("oracle/generated.rs",exe,flags=["-O","-C","debug-assertions="+debug,"-C","overflow-checks="+checked],link=True)
        values=list(map(int,g["run"](exe,checked).split()))
        assert len(values)==3 and sum(values)==n
        results[checked]=dict(zip(("refused","valid","overflow"),values))
    g["evidence"]["rgba_by_overflow_checks"]=results
