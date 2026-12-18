"""Query changes and recheck the same theorems. No changed image is executed."""
from run import SLIDE, SCAN, build, check, require
import os
from pathlib import Path
import subprocess
import sys

# The last column distinguishes equivalent changes from obsolete proofs.
CASES = [
    ("commute",SLIDE,1,"v0.4s, v1.4s, v0.4s","v0.4s, v0.4s, v1.4s",True),
    ("checked",SCAN,0,"row.len*%4","row.len*4",True),
    ("reassociate",SLIDE,1,"sub v0.4s, v0.4s, v2.4s\n    add v0.4s, v1.4s, v0.4s",
                        "sub v16.4s, v2.4s, v1.4s\n    sub v0.4s, v0.4s, v16.4s",True),
    ("earlycount",SLIDE,1,"    str q0, [x0], #16\n    subs x3, x3, #1",
                          "    subs x3, x3, #1\n    str q0, [x0], #16",True),
    ("separated",SCAN,1,"    lsr w3, w3, #0\n    mov x5, #3\n    and x3, x3, x5\n    lsr w4, w4, #0",
                    "    mov x5, #3\n    lsr w3, w3, #0\n    lsr w4, w4, #0\n    and x3, x3, x5",True),
    ("flipped",SCAN,1,"and x3, x3, x5","and x3, x5, x3",True),
    ("flags",SLIDE,1,"    b.ne column","    subs x6, x3, #1\n    b.ne column",False),
    ("tail",SLIDE,0," or sums.len%4!=0","",False),
    ("selective",SLIDE,0,"sums.len%4!=0","sums.len!=4",False),
    ("always",SLIDE,0,"sums.len%4!=0","sums.len>=0",False),
    ("repeated",SLIDE,0,"sums.len!=outgoing.len","sums.len!=incoming.len",False),
    ("logic",SLIDE,0,"incoming.len or","incoming.len and",False),
    ("call",SLIDE,0,"incoming:,outgoing:)","incoming:outgoing,outgoing:incoming)",False),
    ("portable",SLIDE,0,"-%outgoing","+%outgoing",False),
    ("sub",SLIDE,1,"v0.4s, v0.4s, v2.4s","v0.4s, v2.4s, v0.4s",False),
    ("views",SLIDE,1,"x1=base(incoming)\n  bind x2=base(outgoing)",
                     "x1=base(outgoing)\n  bind x2=base(incoming)",False),
    ("stride",SLIDE,1,"len(sums,4)","len(sums,2)",False),
    ("high",SLIDE,1,"    lsr w3, w3, #0\n","",False),
    ("empty",SLIDE,1,"    cbz x3, done\n","",False),
    ("pointer",SLIDE,1,"ldr q0, [x0]","ldr q0, [x0], #16",False),
    ("target",SLIDE,1,"b.ne column","b.ne done",False),
    ("branch",SLIDE,1,"b.ne column","b.eq column",False),
    ("missing",SLIDE,1,"    str q0, [x0], #16\n","",False),
    ("cap",SCAN,0,"row.len>1073741823","row.len>1073741824",False),
    ("early",SCAN,0,"row.len>1073741823 or prev.len!=row.len*%4",
                     "prev.len!=row.len*4 or row.len>1073741823",False),
    ("kscan",SCAN,0,"dst[i2+%2]=v2+%c","dst[i2+%2]=v2+%b",False),
    ("ktail",SCAN,0,"dst[i+%3]=f+%d","dst[i+%3]=f+%c",False),
    ("tailmask",SCAN,1,"mov x5, #3","mov x5, #2",False),
]


def control(root,tag,task,slot,old,new,positive):
    w=root/tag
    w.mkdir()
    src,graph,name,lemma = task
    files=[src,graph]
    before=files[slot].read_text()
    require(before.count(old)==1,tag)
    files[slot]=w/files[slot].name
    files[slot].write_text(before.replace(old,new))
    p=subprocess.run([os.environ["LASER"],"query","region",*files,"--value-input","--caller",name],
                     cwd=w,text=True,capture_output=True)
    if p.returncode:
        require(tag=="high" and p.returncode==1 and p.stderr.strip()==
                "region: edit value input needs a clean, single region with ordinary views",p.stderr[:160])
        (w/"rejection").write_text(p.stderr)
        print(tag,"query refused",p.stderr.splitlines()[0][:120])
        return
    require(tag!="high","unexpected acceptance of unnormalized W input")
    require(p.stdout!=build.run(w,os.environ["LASER"],"query","region",src,graph,"--value-input","--caller",name),"unchanged input")
    kind=("routes","unsolved goals")
    if tag=="call":
        kind=("forwarded","Tactic `decide` proved")
    elif tag=="tailmask":
        kind=("machine","unsolved goals")
    elif tag in ("missing","empty"):
        kind=("group","`simp` made no progress")
    elif tag in ("views","stride","flags","pointer","sub","target"):
        kind=("group","unsolved goals")
    elif tag in ("portable","kscan","ktail"):
        kind=("quoted","unsolved goals")
    elif slot:
        kind=("decoded","Tactic `decide` proved")
    check(w,p.stdout,lemma,tag,None if positive else kind)


def unnormalized(root):
    # The compiler already refuses removal. Exercise the Lean semantics
    # directly by replacing LSR W3,W3,#0 with MOV X6,#0, keeping all PCs.
    w=root/"opaque"
    w.mkdir()
    src,graph,name,lemma=SLIDE
    unit=build.run(w,os.environ["LASER"],"query","region",src,graph,"--value-input","--caller",name)
    old=f"words := [{0x53007C63},"
    require(unit.count(old)==1,"expected normalization as first word")
    altered=unit.replace(old,f"words := [{0xD2800006},")
    check(w,altered,lemma,"opaque",("beginRow","unsolved goals"))


if __name__=="__main__":
    out=Path(sys.argv[1]).resolve()
    out.mkdir()
    for c in CASES:
        if len(sys.argv)==2 or c[0] in sys.argv[2:]:
            control(out,*c)
    if len(sys.argv)==2 or "opaque" in sys.argv[2:]:
        unnormalized(out)
