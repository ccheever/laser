name="sound"
workspace="game"
packages=["exact-game-web-sound","exact-game-web-sounding","exact-game-web-fixture","exact-game-audio-player"]
vendors={"sound/encoder":"game/sound/encoder","sound/stream":"game/sound/stream","web/session":"game/web/session"}
def prefix(read): return read("sound/encoder")
tests=["game/web/sounding/tests/"+t+".rs" for t in ["native","deliveries","alloc"]]
workload="delivery counter lookup"
seeds=[("return world","return not world"),("completed==1","completed==2"),("return status","return 0"),
       ("i>=","i>"),("return batch.len","return 0"),("5*keys","4*keys"),("\treturn 1\n","\treturn 0\n"),
       ("\treturn 2\n","\treturn 1\n"),("gwn_confirm() -> u32:\n\treturn 3","gwn_confirm() -> u32:\n\treturn 0")]
skip=("    let mut reader = None;", "    return 0; let mut reader = None;")

def extra(g,libs):
    for checked,debug in [("yes","no"),("no","yes")]:
        exe=g["work"]/"width"
        g["rustc"]("oracle/width.rs",exe,flags=["-O","-C","debug-assertions="+debug,"-C","overflow-checks="+checked],link=True)
        g["counts"]["width_checked_"+checked]=int(g["run"](exe,checked))
    # The first-step control alone cannot detect returning Session::take
    # directly after cloning the reader. Disturb only the final K answer.
    from pathlib import Path
    w=g["work"]/"status"
    w.mkdir(exist_ok=True)
    source=Path("oracle/adapter/lib.rs").read_text()
    call="k::gwn_take(step,status).unwrap()"
    assert source.count(call)==1
    control="""{
        let decision=k::gwn_take(step,status).unwrap();
        if step!=2 { decision }
        else if std::env::var_os("RESTORE_TAKE").is_some() { status }
        else { (decision+1)%3 }
    }"""
    src=w/"status.rs"
    src.write_text(source.replace(call,control))
    name="exact_game_web_sound"
    deps=dict(libs)
    deps.pop(name)
    lib=w/("lib"+name+".rlib")
    g["rustc"](src,lib,deps,["--crate-type=rlib","--crate-name",name],True)
    deps[name]=lib
    exe=w/"oracle"
    g["rustc"]("oracle/harvest.rs",exe,deps)
    g["env"].pop("RESTORE_TAKE",None)
    assert g["run"](exe)!=g["stock"],"final K take status unused"
    g["env"]["RESTORE_TAKE"]="1"
    try:
        assert g["run"](exe)==g["stock"],"Rust take status failed to restore trace"
    finally:
        del g["env"]["RESTORE_TAKE"]
    g["counts"]["take_status_control"]=1
