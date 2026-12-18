"""Post-trial comparison only. Requires a completed primary build directory."""
import csv
import json
import os
from pathlib import Path
import re
import sys

import measure as m

P = m.HERE
m.ARMS = ("four","eight","paired","sliced","tuned")
m.NAMES = ["_"+a+"_make" for a in m.ARMS]+["_four","_eight","_paired","_tuned_read","_natural_read"]
m.LIBS = ["controls.o","private.o"]
PAIRS = [(a,"tuned") for a in m.ARMS[:-1]]+[("four","paired"),("eight","paired")]
# Only the reviewed leaf questions. No relocations, private stack,
# callee-saved registers or calls. x0..2 point at top, bottom and output.
QUESTIONS = {
    "four": (P/"fern/row.lsrm",31,"f5711ab71ba5419c83c9a95d50db3fa1a1977cba8cbdac0f97e6a45988d6ffa7"),
    "eight": (P/"fern/row8.lsrm",41,"1234014a351e5c33cf3fc938d1ae4a6fa72b064fd26a3305d9952ff81d9e95bf"),
}


def private(w,questions=QUESTIONS):
    laser=os.environ["LASER"]
    cases=m.run(w,sys.executable,P/"fern/cases.py")
    (w/"cases").write_text(cases)
    expected={}
    asm=".subsections_via_symbols\n.text\n"
    for symbol,(name,n,digest) in questions.items():
        inputs=[P/"fern/pyramid.lsrk",name]
        text=m.run(w,laser,"query","region",*inputs,"--value-input")
        path=w/(name.stem+".lean")
        path.write_text(text)
        if m.digest(path)!=digest:
            raise ValueError("Different question. Recheck the calling convention and body.")
        values=re.findall(r"^  words := (\[[0-9, ]+\])",text,re.M)
        assert len(values)==1
        words=json.loads(values[0])
        assert len(words)==n
        log=m.run(w,laser,"test-region",*inputs,"--replay","cases","--exact-body")
        print(log,end="")
        assert f"{n} unchanged body words" in log and "84 cases (84 expected)" in log
        asm+=f".globl _{symbol}\n_{symbol}:\n"
        asm+="".join(f".long {x}\n" for x in words)
        expected["_"+symbol]=b"".join(x.to_bytes(4,"little") for x in words)
    (w/"private.s").write_text(asm)
    m.run(w,"clang","-c","private.s","-o","private.o")
    return expected


def check_words(exe,positions,expected):
    data=exe.read_bytes()
    for symbol,body in expected.items():
        i=int(positions[symbol],16)-0x100000000
        assert i>=0 and data[i:i+len(body)]==body


def build(parent,w):
    w.mkdir()
    assert m.digest(parent/"fern/pyramid.lsrk")==m.digest(P/"fern/pyramid.lsrk")
    expected=private(w)
    code=(P/"rust/pyramid.rs").read_text()+"\n"+(P/"controls.rs").read_text()
    (w/"all.rs").write_text(code)
    m.run(w,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
          "-Ctarget-cpu=native","-Cpanic=abort","all.rs","-o","controls.o")
    driver=(P/"driver.c").read_text()
    intro=driver[:driver.index("U expert_make")]
    rest=driver[driver.index("typedef struct { const char *name;"):]
    arms="".join('    {"%s",%s_make,%s_read},\n'%(a,a,"natural" if a=="sliced" else "tuned")
                 for a in m.ARMS)
    rest=rest[:rest.index('    {"fern"')]+arms+rest[rest.index("};\n\nenum"):]
    # Every arm is distinct here.
    (w/"diagnosis.c").write_text(intro+(P/"traverse.c").read_text()+rest.replace("k<COUNT-1","k<COUNT").replace(
        "four implementations","five implementations"))
    m.run(w,"clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-I",parent,
          "-c","diagnosis.c","-o","driver.o")
    m.link(w)
    with (w/"positions.csv").open() as f:
        for row in csv.DictReader(f):
            exe=w/(row["order"]+row["link"])
            check_words(exe,row,expected)
            print(exe.name,m.run(w,exe).strip())
    m.measure(w)


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    if len(sys.argv)==2:
        parent=Path(sys.argv[1]).resolve()
        root=parent/"diagnostic"
        build(parent,root)
    else:
        root=P/"diagnostic"
    m.report(root/"samples.csv",PAIRS)
