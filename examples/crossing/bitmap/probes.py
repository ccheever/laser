"""Change only source requests. Never edit an object or executable."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
from run import HERE, run


def probe(w, name, replace, target, error=None, extra=()):
    src = w/name
    shutil.copytree(HERE/"gold",src)
    p = src/"tile.lsrk"
    text = p.read_text()
    for old,new in replace:
        assert old in text
        text = text.replace(old,new,1)
    if name == "widen":
        text = "".join(s.split(" words 0x")[0]+"\n" for s in text.splitlines())
    p.write_text(text)
    args = [os.environ["LASER"], "build", "pixels.lsrk", "--release", "--json",
            "--symbol-prefix", "gold_", "--codegen-group", "tile,pixels", "--value-calls",
            "--value-result", "pixels.different,tile.scan"]
    flags = ["--prove-asm", "--asm-only", "tile.pair,tile.odd,tile.total",
             "--emit-caller", "pixels.different", "--require-loop-words",
             "pixels.value_different=tile.pair@"+str(target)]
    result = subprocess.run(args+flags+list(extra)+["--emit-abi","native","--static-lib","native/lib.a"],
                            cwd=src,text=True,capture_output=True)
    if error:
        assert result.returncode and error in result.stderr, result.stderr
        print(name,error)
        return
    assert not result.returncode, result.stderr
    j = json.loads(result.stdout)
    assert j["caller_model"]["roots"][0]["packets"] == [0,1,2]
    assert len(j["selected"]) == 3
    run(src,*args,"--portable-blocks","--emit-abi","plain","--static-lib","plain/lib.a")
    (src/"check.c").write_text("""
#include "pixels.h"
#include <assert.h>
int main(void) {
    uint64_t a[128]={0}, b[128];
    for(int i=0;i<128;i++) b[i]=UINT64_MAX;
    gold_k_pair_different result = gold_value_different(
        (LaserSliceU64){a,128}, (LaserSliceU64){b,128});
    assert(result.status==0 && result.value==0);
}
""")
    for mode in ("plain","native"):
        run(src,"clang","-O3","-I"+mode,"check.c",mode+"/lib.a","-o","check")
        run(src,"./check")
        print(name,mode,"returned zero for 8192 differing pixels")


if __name__ == "__main__":
    assert __debug__
    w = Path(sys.argv[1]).resolve()
    w.mkdir()
    probe(w,"pin",[("words 0xad400c02","words 0xad400c03")],43,"instruction 1 requires word")
    probe(w,"budget",[],42,"exceeds 42")
    probe(w,"widen",[("add v0.16b, v0.16b, v2.16b","uadalp v0.8h, v2.16b")],43,
          "unsupported fixed instruction")
    exe = Path(sys.argv[2]).resolve()/"first0"
    assert exe.is_file()
    probe(w,"link",[],43,"one top-level forward blocks loop",
          ["--unroll-loop","pixels.different=2","--require-linked-fold","raw="+str(exe)])
    probe(w,"overflow",[("if n>120: n=120","if n>128: n=128")],43)
