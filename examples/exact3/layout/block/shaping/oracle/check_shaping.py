from packets import *
from build_shaping import source
import sys
name="shaping"
fixture=Path("shaping/oracle/stock.bin.xz")
def program():
    return source()+Path("shaping/oracle/cache_test.lsrk").read_text()
def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
