"""Run in a kmutate copy, against the committed vectors only."""
import lzma
import os
from pathlib import Path
import struct
import subprocess
import sys

import vectors
import wasm

assert Path.cwd().resolve()==Path(os.environ["KMUTATE_ROOT"]).resolve()
scratch=Path.cwd()/".mutant"
scratch.mkdir(exist_ok=True)
os.environ["TMPDIR"]=str(scratch)
sys.path.insert(0,"geometry/oracle")
from run import join, laser, production
import frame_check
import trim_check
import vertical_check


def check(*args):
    subprocess.run(args,timeout=35,check=True)


def compile_wasm(source):
    path=scratch/"mutant.lsrk"
    path.write_text(source)
    out=scratch/"test.wasm"
    check(laser,"build",path,"--target=wasm32","--release","--lean",
          "--force-all-checks","-o",out,"--json")
    return out


def tests(source):
    path=scratch/"test.lsrk"
    path.write_text(source)
    check(laser,"test",path,"--json")


def bands(name):
    stock=lzma.decompress(Path("oracle/stock.bin.xz").read_bytes())
    extra=vectors.fixture(Path("oracle/vectors.txt").read_bytes())
    source=join(production)
    # A native arena initializes all newly reserved slots. The Wasm
    # buffer also exercises the explicit first-root initialization.
    out=compile_wasm(wasm.fixed(source))
    (scratch/"stock").write_bytes(stock)
    (scratch/"extra").write_bytes(vectors.batch(extra))
    check("node","oracle/wasm.mjs",out,scratch/"extra",scratch/"stock")
    if name=="wasm":
        return
    p=0
    while p<len(stock):
        size=struct.unpack_from("<I",stock,p)[0]
        p+=4
        extra.append(stock[p:p+size])
        p+=size
    assert p==len(stock)
    tests(source+Path("bands/tests.lsrk").read_text()+vectors.tests(extra,400))


def geometry(name):
    files=frame_check.files
    cases=[("metrics","frame","frame")]
    private=""
    if name=="vertical":
        files=vertical_check.files
        cases=[("vertical","vertical")]
    elif name=="trim":
        files=trim_check.files
        cases=[("trim","trim")]
    elif name in ("intrinsics","empty"):
        if name=="empty":
            private=Path("geometry/oracle/frame_private.lsrk").read_text()
    elif name in ("metrics","resolution","style_input"):
        if name=="resolution":
            private=Path("geometry/oracle/length_private.lsrk").read_text()
        if name=="style_input":
            private=Path("geometry/oracle/frame_private.lsrk").read_text()
        cases=[("metrics","sizing"),("metrics","values","value"),*cases]
    elif name in ("logical","geometry"):
        files=[*files,"geometry/oracle/wire.lsrk","geometry/trim.lsrk","geometry/oracle/trim_check.lsrk"]
        cases=[("wasm","geometry"),*cases,("trim","trim")]
    else:
        raise ValueError(name)
    source=join(files)
    out=compile_wasm(source)
    for driver,stem,*args in cases:
        path=scratch/(stem+".bin")
        data=lzma.decompress(Path("geometry/oracle",stem+".bin.xz").read_bytes())
        path.write_bytes(data)
        check("node","geometry/oracle/"+driver+".mjs",out,path,*args)
        if stem=="trim":
            private=trim_check.protocol(trim_check.split(data))
    if private:
        tests(source+private)


path=Path(sys.argv[1])
{"bands":bands,"geometry":geometry}[path.parent.name](path.stem)
