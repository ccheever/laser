"""Build the frozen entries and replay the independent machine submission."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
YUV = "4eed9864f8455fe8b96cedaa39336f2e31e0b101bcf6eed0cf7ef9ef691e5007"
K = ("opal","jade")
LIBS = ("opal/native/lib.a", "jade/native/lib.a", "rust.o", "yuv.o")
CC = ("clang","-std=c11","-Wall","-Wextra","-Werror","-mcpu=native","-O3","-I.")


def run(w,*args):
    return subprocess.check_output(args,cwd=w,text=True)


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def identity(root):
    keys = [digest(Path(os.environ[k])) for k in ("LASER","LASER_LEAN_CHECK")]
    with (root/"tools.json").open("x") as out:
        json.dump(dict(zip(("compiler","checker"),keys)),out)
    return keys


def build(root,libyuv,replication=False):
    root.mkdir()
    tools = identity(root)
    frozen = [
        'ddadd1783f047d58ff9896cc719708c4e2dd25938d8ce35aee3f354ad904bd0b',
        'adf4a3a2230b6f9de4113cf46a40d424abd995bad94350214793db3e6830fed2',
    ]
    if replication:
        (root/'replication.txt').write_text('Separate build, excluded from the frozen contest.\n')
    elif tools!=frozen:
        raise ValueError('Different tool hashes. Use --replication with a fresh output directory.')
    source = libyuv/"source/row_neon64.cc"
    assert digest(source)==YUV
    run(root,"clang++","-mcpu=native","-O3","-I",libyuv/"include","-c",source,"-o","yuv.o")
    run(root,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
        "-Ctarget-cpu=native","-Cpanic=abort",HERE/"rust/area.rs","-o","rust.o")
    for a in K:
        target = root/a
        shutil.copytree(HERE/a,target)
        log = run(target,os.environ["LASER"],"build","area.lsrk","--release","--json",
                  "--symbol-prefix",a+"_","--emit-abi","native","--static-lib","native/lib.a")
        (target/"build.json").write_text(log)
        print(a, digest(target/"area.lsrk"), digest(target/"native/lib.a"))
    run(root,*CC,HERE/"check.c",*LIBS,"-Wl,-dead_strip","-o","check")
    print(run(root,root/"check"),end="")
    run(root,*CC,"-c",HERE/"time.c","-o","time.o")


def replay(root,graph="scan.lsrm"):
    w = root/"jade"
    run(w,sys.executable,"fixture.py")
    leaf = None
    for case,caller,n,calls in [("cases","extend",64,62),("images","construct",10,38)]:
        text = run(w,os.environ["LASER"],"test-region","area.lsrk",graph,
                   "--replay",case,"--exact-body","--caller",caller,"--json")
        j = json.loads(text)
        with (w/(Path(graph).stem+"-"+caller+".json")).open("x") as out:
            out.write(text)
        assert j["passed"] and j["test_only"] and not j["selectable"] and not j["proved"]
        assert j["direct_site_checked"] and j["caller"]==caller and j["region_calls"]==calls
        assert j["cases"]==j["expected_cases"]==n and j["direct_linked_words"]==j["source_words"]
        assert leaf is None or j["direct_leaf_blake3"]==leaf
        leaf = j["direct_leaf_blake3"]
        print(caller,graph,n,calls,j["steps"],j["source_words"],leaf)


if __name__=="__main__":
    assert __debug__
    root = Path(sys.argv[1]).resolve()
    assert sys.argv[3:] in ([],["--replication"])
    build(root,Path(sys.argv[2]).resolve(),bool(sys.argv[3:]))
    replay(root)
