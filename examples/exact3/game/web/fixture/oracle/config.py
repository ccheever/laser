from pathlib import Path
name="fixture"
workspace="game"
packages=["exact-game-web-fixture","exact-game-hosted","exact-game-web-store"]
vendors={}
for group,path,names in [("web","game/web","bytes schema names page diagnostics exports session rows"),
                         ("base","base/snapshot","text number fields radix"),
                         ("data","game/data","text escape view")]:
    vendors.update({group+"/"+n:path+"/"+n for n in names.split()})
def replay_prefix(read):
    data=read("data/text")
    return "\n".join([read("base/fields"),read("base/number").split("\n",1)[1],
                      data[data.index("const GD_NONE:"):data.index("@export_abi\npub fn gd_utf8")],
                      data[data.index("fn gd_copy"):data.index("@export_abi\npub fn gd_text")]])
def prefix(read):
    # Same declaration selection as the web owner. Keep the snapshot intact.
    web=read("web/bytes")
    data=read("data/text")
    view=read("data/view")
    return "\n".join([read("base/fields"),read("base/number").split("\n",1)[1],
        read("base/radix"),read("base/text").split("// Case data")[0],
        read("data/escape"),view[view.index("fn gd_escapes"):view.index("fn gd_escape_scalar")],
        data[:data.index("fn gd_digits")],data[data.index("fn gd_copy"):data.index("@export_abi\npub fn gd_text")],
        web[:web.index("@export_abi\npub fn gw_size")],web[web.index("@export_abi\npub fn gw_extent"):],
        Path("registry.lsrk").read_text(),read("web/names"),read("web/page"),read("web/diagnostics"),
        "@export_abi\npub fn gw_payload"+read("web/schema").split("pub fn gw_payload")[1]])
tests=["game/web/fixture/tests/native.rs","game/hosted/tests/contract.rs"]
skip=("        let w=sim.world();","        return \"{}\".into(); let w=sim.world();")
workload="panic routing"
seeds=[("bits: at, is_signed: false","bits: at, is_signed: true"),("4294967295","4294967294"),("now+1","now+2"),("fixture panic","fixture fault"),
       ("if present:","if not present:"),("if not delivery:","if delivery:"),("n: pointer.a","n: pointer.b"),
       ("if dst.len<n:","if dst.len<=n:"),("return true","return false"),("647269667401","647269667400")]
def stock(g,libs):
    for checked,debug in [("yes","no"),("no","yes")]:
        exe=g["work"]/"tick"
        g["rustc"]("oracle/tick.rs",exe,flags=["-O","-C","debug-assertions="+debug,"-C","overflow-checks="+checked],link=True)
        g["counts"]["ticks_checked_"+checked]=int(g["run"](exe,checked))
    g["tests"]("stock fixture",g["cargo"]("test",["exact-game-web-fixture"],"--lib","--test","native","--example","schema"))
    g["rustc"](g["root"]/"game/web/fixture/examples/schema.rs",g["work"]/"stock",libs)
    g["page"]=g["run"](g["work"]/"stock")
def extra(g,libs):
    import shutil
    w=g["work"]
    g["env"]["N"]="1000000"
    g["rustc"]("oracle/registry.rs",w/"registry",flags=["-O"],link=True)
    outcomes=list(map(int,g["run"](w/"registry").split()))
    assert sum(outcomes)==1000000 and all(outcomes)
    g["evidence"]["registry"]=dict(zip(["inserted","existing","refused"],outcomes))
    src=g["root"]/"game/web/fixture"
    for f in ("schema","page","names"):
        shutil.copyfile("oracle/adapter/"+f+".rs",w/(f+".rs"))
    (w/"tests/sidecar").mkdir(exist_ok=True,parents=True)
    shutil.copyfile(src/"tests/sidecar/schema.rs",w/"tests/sidecar/schema.rs")
    g["rustc"](w/"schema.rs",w/"schema",libs,["--test"])
    g["tests"]("sidecar",g["run"](w/"schema"))
    g["rustc"](w/"schema.rs",w/"page",libs)
    assert g["run"](w/"page")==g["page"]
    g["counts"]["schema_bytes"]=len(g["page"].encode())
def prepare(g,libs):
    # Exercise the kept example against this fixture and the K store.
    src=Path("../store")
    status=(src/"vendor/web/session.lsrk").read_text().split("@export_abi\npub fn gw_reserve")[0]
    original=g["env"]["TINY_ABI"]
    w=g["work"]
    dst=w/"resume.lsrk"
    dst.write_text(status+(src/"store.lsrk").read_text())
    g["run"](g["laser"],"build",dst,"--release","--lean","--emit-abi",w/"resume","--static-lib",w/"libresume.a")
    g["env"]["TINY_ABI"]=str(w/"resume/resume.rs")
    out=w/"libexact_game_web_store.rlib"
    g["rustc"](src/"oracle/adapter/lib.rs",out,libs,["--crate-type=rlib","--crate-name","exact_game_web_store","-L","native="+str(w),"-l","static=resume"])
    libs["exact_game_web_store"]=out
    g["env"]["TINY_ABI"]=original
    kept=g["root"]/"game/web/fixture/examples/kept.rs"
    g["rustc"](kept,w/"libkept.rlib",libs,["--crate-type=rlib","--crate-name","kept"])
    check=w/"kept_probe.rs"
    check.write_text("fn main(){let mut s=exact_game_web::Session::new(1,1);assert_eq!(kept::resume_live(&mut s),1);}")
    g["paths"].add(w)
    g["rustc"](check,w/"kept",dict(libs,kept=w/"libkept.rlib"))
    g["run"](w/"kept")
    g["counts"]["kept"]=1

def supplement(g):
    g["env"]["CARGO_PKG_NAME"]="exact-game-web-fixture"
    w=g["work"]
    libs=g["deps"]()
    g["paths"].add(w)
    src=g["root"]/"game/web/fixture/tests/probes/lib.rs"
    def probe():
        g["rustlib"]("refusal_probes",src,libs,False)
        g["rustc"]("oracle/probe.rs",w/"probe",libs)
        libs.pop("refusal_probes")
        return g["run"](w/"probe")
    original=probe()
    libs["exact_game_web_store"]=w/"libexact_game_web_store.rlib"
    assert probe()==original
    assert len(original.splitlines())==7
    g["counts"]["probe_sessions"]=7
    import runpy
    runpy.run_path("oracle/probe_check.py")["compare"](g,libs,src,original)
