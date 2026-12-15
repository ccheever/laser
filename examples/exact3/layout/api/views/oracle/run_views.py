from common import *
from collect import collect
import hashlib, lzma

pin=Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else Path("../oracle/compiler-pin")
e={"rust":"fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f","compiler":pin.read_text().strip(),"host":platform.platform()}
def build():
    prod=OUT/"views.lsrk"
    prod.write_text(source("oracle/scroll.lsrk"))
    e["rung1"]={"commands":["laser verify views.lsrk --target={native64,wasm32} --lean --json",
        "laser build views.lsrk --target=native64 --release --lean --emit-abi . --static-lib libviews.a --json",
        "laser build views.lsrk --target=wasm32 --release --lean -o views.wasm --json"]}
    for target,flags in [("native64",["--emit-abi",OUT,"--static-lib",OUT/"libviews.a"]),("wasm32",["-o",OUT/"views.wasm"])]:
        e["rung1"][target]=lead.verify(prod,target)
        lead.build(prod,target,flags)
    return prod

def main():
    prod=build()
    if sys.argv[1:]==["build"]:return
    observed=collect(HERE,OUT,suite)
    data=generate("stock",lib(RUST,{}))
    assert data==lzma.decompress(Path("oracle/values.xz").read_bytes())
    tests,counts=replay(data)
    p=OUT/"replay.lsrk"
    p.write_text(source("oracle/scroll.lsrk","oracle/replay.lsrk")+tests)
    report=json.loads(run(LASER,"test",p,"--json",capture=True))
    assert report["ok"] and report["passed"]==tests.count("fn test_")
    e["replay"]={"command":"laser test replay.lsrk --json","suite":observed,"passed":report["passed"],"arms":report["arms"],"values":sum(counts.values()),"ops":counts}
    print(e)
    Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
if __name__=="__main__":main()
