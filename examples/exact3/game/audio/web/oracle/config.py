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
