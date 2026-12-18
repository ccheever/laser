"""Private schedule diagnostic. Run with assertions and a primary build directory."""
import csv
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
P = HERE.parent
sys.path.insert(0, str(P))
import diagnose as d
import measure as m
import linked

# @ref LLP 0049.015.000#revision — pin complete questions including decoder,
# portable source, register ABI and exact words. No selection in release.
QUESTIONS = {
    "four": (P/"fern/row.lsrm",31,"7e89c2507cd724974d7ff92024f28953c97251821e6b0023d474399a979fc05b"),
    "split": (HERE/"split.lsrm",31,"edd33dd9d858afe9e7c577f3a986a8eecedd96d77f1ec2b431c5511f0d7129c3"),
    "lookup": (HERE/"lookup.lsrm",45,"5c3a28af48d741f2c00b75d70e28b9fbfbca677117aefd8918e3d15c2ede1bc8"),
}
ROWS = [*QUESTIONS,"rsplit","paired"]
m.ARMS = (*ROWS,"tuned","expert","repeat")
m.NAMES = ["_"+a+"_make" for a in m.ARMS[:-1]] + ["_"+a for a in ROWS]
m.NAMES += ["_tuned_read","_ScaleARGBRowDown2Box_NEON","_ScaleARGBRowDown2Box_C"]
m.TRIALS = range(4*len(m.ARMS))
PAIRS = [("lookup",a) for a in m.ARMS if a!="lookup"]
PAIRS += [("split","four"),("split","rsplit"),("paired","rsplit"),("paired","tuned")]


def driver():
    src = (P/"driver.c").read_text()
    traversal = (P/"traverse.c").read_text()
    before = src[:src.index("typedef struct { const char *name;")]
    rest = src[len(before):]
    shared = traversal[traversal.index("typedef U Row"):traversal.index("U four_make")]
    shared = shared.replace("four, eight, paired",", ".join(ROWS))
    for a in ROWS:
        shared += f"""
U {a}_make(U w,U h,Read src,Write dst,U *ok) {{
    return traverse(w,h,src,dst,ok,{a},4);
}}
"""
    arms = "".join('    {"%s",%s_make,tuned_read},\n' %
                   (a,"lookup" if a=="repeat" else a) for a in m.ARMS)
    rest = rest[:rest.index('    {"fern"')]+arms+rest[rest.index("};\n\nenum"):]
    return before+shared+rest.replace("four implementations","seven implementations")


def prove(w):
    # Use the very question whose words are linked. Replay the shared
    # library in its own namespace with this question's embedded model.
    facts = P.parents[2]/"lean/LaserCheck/LaserCheck/TableFacts.lean"
    text = facts.read_text()
    header = "import LaserCheck.EditOutcome\n"
    assert text.startswith(header)
    unit = (w/"lookup.lean").read_text()+"\n"+text[len(header):]+"\n"+(HERE/"Order.lean").read_text()
    (w/"Order.lean").write_text(unit)
    result = m.run(facts.parents[1],"lake","env","lean",w/"Order.lean")
    assert result.strip()=="'Direct.lookupOrder' depends on axioms: [propext, Classical.choice, Quot.sound]",result
    print(result,end="")


def build(parent,w):
    w.mkdir()
    assert m.digest(parent/"fern/pyramid.lsrk")==m.digest(P/"fern/pyramid.lsrk")
    m.LIBS = ["controls.o","private.o",parent/"scale_neon64.o",parent/"scale_common.o"]
    expected = d.private(w,QUESTIONS)
    prove(w)
    text = "\n".join(p.read_text() for p in [P/"rust/pyramid.rs",P/"controls.rs",HERE/"other.rs"])
    (w/"all.rs").write_text(text)
    m.run(w,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
          "-Ctarget-cpu=native","-Cpanic=abort","all.rs","-o","controls.o")
    (w/"driver.c").write_text(driver())
    m.run(w,"clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-I",parent,
          "-c","driver.c","-o","driver.o")
    tools = {k:m.digest(os.environ[k]) for k in m.TOOLS}
    tools.update({Path(f).name:m.digest(w/f) for f in [*m.LIBS,"driver.o","Order.lean"]})
    m.link(w)
    with (w/"positions.csv").open() as f, (w/"linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256",file=out)
        for row in csv.DictReader(f):
            exe = w/(row["order"]+row["link"])
            addresses = {n:int(row[n],16) for n in m.NAMES}
            linked.inspect(exe,addresses,expected,ROWS,out)
            tools[exe.name] = m.digest(exe)
            print(exe.name,m.run(w,exe).strip())
    return tools


def record(w,tools):
    for name in ["positions.csv","linked.csv","samples.csv"]:
        tools[name] = m.digest(w/name)
    (w/"objects.json").write_text(json.dumps(tools,indent=2)+"\n")


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    if len(sys.argv)==2:
        parent = Path(sys.argv[1]).resolve()
        work = parent/"tables"
        tools = build(parent,work)
        m.measure(work)
        record(work,tools)
    else:
        work = HERE
    m.report(work/"samples.csv",PAIRS)
