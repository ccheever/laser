name="web"
workspace="game"
packages=["exact-game-audio-web","exact-game-audio-player"]
vendors={"player/player":"game/player/player","player/types":"game/player/types","player/transport":"game/player/transport"}
def prefix(read):
    return "@export_abi\npub fn ply_bank"+read("player/player").split("pub fn ply_bank")[1].split("@export_abi")[0]
tests=[]
variants=[[],["--cfg","plain"]]
seeds=[("word!=0","word==0"),("bytes[i]=0","bytes[i]=1"),("plain: true","plain: false"),("return bits","return 0"),("if failed:","if not failed:"),("which>=","which>"),("5*keys","4*keys"),("return receipt.len","return 0")]
skip=("k::gaw_count(&p.all(),which).unwrap()","0")
workload="counter read and missing index"
more=["plain.lsrk"]

def extra(g,libs):
    for checked,debug in [("yes","no"),("no","yes")]:
        exe=g["work"]/"width"
        g["rustc"]("oracle/width.rs",exe,flags=["-O","-C","debug-assertions="+debug,"-C","overflow-checks="+checked],link=True)
        g["counts"]["width_checked_"+checked]=int(g["run"](exe,checked))
