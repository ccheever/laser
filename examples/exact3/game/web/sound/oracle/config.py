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
