"""Pair two toolchains and two loop spellings under one public ABI. See LLP 0049.015.001."""
import csv
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
P = HERE.parent
sys.path.insert(0, str(P))
import linked
import measure as m

EXTRA = ("prior","count","oldcount")
m.ARMS = ("fern",*EXTRA,*m.ARMS[1:])
m.TRIALS = range(4*len(m.ARMS))


def build(w,yuv):
    m.build(w,yuv,True)
    original = P/"fern/pyramid.lsrk"
    counted = HERE/"counted.lsrk"
    marker = b"// One output row consumes"
    assert original.read_bytes().split(marker)[1] == counted.read_bytes().split(marker)[1]
    for arm in EXTRA:
        source = original if arm=="prior" else counted
        compiler, checker = ("LASER","LASER_LEAN_CHECK") if arm=="count" else ("PRIOR","PRIOR_CHECK")
        folder = w/arm
        folder.mkdir()
        (folder/"pyramid.lsrk").write_bytes(source.read_bytes())
        env = dict(os.environ, LASER_LEAN_CHECK=os.environ[checker], LASER_CACHE_DIR=str(folder/"cache"))
        result = subprocess.check_output([env[compiler],"build","pyramid.lsrk","--release","--json",
            "--symbol-prefix",arm+"_","--emit-abi","native","--static-lib","native/lib.a"],
            cwd=folder,env=env,text=True)
        (folder/"build.json").write_text(result)
        m.LIBS.append(arm+"/native/lib.a")
    m.NAMES[2:2] = ["_"+a+"_"+f for a in EXTRA for f in ("make","read")]
    src = (P/"driver.c").read_text().replace("four implementations","seven implementations")
    decls = "".join(f"extern Build {a}_make;\nextern Get {a}_read;\n" for a in EXTRA)
    arms = "".join('{"%s",%s_make,%s_read},\n    '%(a,a,a) for a in EXTRA)
    src = src.replace("extern Build natural_make",decls+"extern Build natural_make")
    src = src.replace('{"natural",',arms+'{"natural",')
    (w/"driver.c").write_text(src)
    m.run(w,"clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-I.",
          "-c","driver.c","-o","driver.o")
    tools = {k:m.digest(os.environ[k]) for k in (*m.TOOLS,"PRIOR","PRIOR_CHECK")}
    for name in [*m.LIBS,"driver.c","driver.o","fern/pyramid.lsrk","count/pyramid.lsrk"]:
        tools[name] = m.digest(w/name)
    m.link(w)
    with (w/"positions.csv").open() as f, (w/"linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256",file=out)
        for row in csv.DictReader(f):
            exe = w/(row["order"]+row["link"])
            linked.inspect(exe,{n:int(row[n],16) for n in m.NAMES},out=out)
            tools[exe.name] = m.digest(exe)
            print(exe.name,m.run(w,exe).strip())
    m.measure(w)
    for name in ["positions.csv","linked.csv","samples.csv"]:
        tools[name] = m.digest(w/name)
    (w/"objects.json").write_text(json.dumps(tools,indent=2)+"\n")


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    work = HERE
    if len(sys.argv)==3:
        work = Path(sys.argv[1]).resolve()
        build(work,Path(sys.argv[2]).resolve())
    elif len(sys.argv)!=1:
        raise SystemExit("run.py [fresh-directory libyuv-directory]")
    pairs = [("fern",a) for a in ("prior","natural","tuned","expert","repeat")]
    pairs += [("count",a) for a in ("oldcount","fern","natural","tuned","expert")]
    m.report(work/"samples.csv",pairs)
