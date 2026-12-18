"""Replay the checked caller, then bind the Lean question to the linked private body."""
import argparse
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
APP = HERE.parent
ROOT = APP.parents[2]
sys.path.insert(0,str(APP))
import build
import replay

TOOL = (ROOT/"lean/LaserCheck/lean-toolchain").read_text().strip()
SLIDE = (APP/"slide.lsrk", APP/"slide.lsrm", "slide", "SlideProof")
SCAN = (APP/"jade/area.lsrk", APP/"jade/tree.lsrm", "extend", "ScanProof")


def replacements():
    for stem,(src,_,name,lemma) in (("delta",SLIDE), ("placed",SLIDE),
                                    ("early",SCAN), ("rebound",SCAN)):
        yield stem,(src,HERE/"schedules"/(stem+".lsrm"),name,lemma)


def require(condition,detail):
    if not condition:
        raise ValueError(detail)


def digest_tool(w):
    source = ROOT/"crates/laser-sunfish/src/blake3.rs"
    (w/"digest.rs").write_text(f'#[path={json.dumps(str(source))}] mod hash;\n'
        'fn main(){ for p in std::env::args().skip(1) {'
        'println!("{}",hash::blake3_hex(&std::fs::read(p).unwrap())); }}')
    build.run(w,"rustc","--edition=2024","digest.rs","-o","digest")


def question(w,src,graph,name):
    query = [os.environ["LASER"],"query","region",src,graph]
    (w/"body").write_text(build.run(w,*query,"--value-input"))
    unit = build.run(w,*query,"--value-input","--caller",name)
    require(unit.startswith((w/"body").read_text()),"body differs")
    (w/"question").write_text(unit)
    listing = json.loads(build.run(w,*query,"--json"))
    ops = listing["code"]
    require([o["offset"] for o in ops]==list(range(0,4*len(ops),4)),"word offsets")
    (w/"image").write_bytes(b"".join(int(o["word"],16).to_bytes(4,"little") for o in ops))
    return unit,listing


def lean(w,path,export=False):
    output=["-o",path.stem+".olean"] if export else []
    p=subprocess.run(["lean","-j2","-M2048","-DwarningAsError=true",*output,path.name],cwd=w,
                     env=dict(os.environ,ELAN_TOOLCHAIN=TOOL,LEAN_PATH=str(w)),
                     capture_output=True,text=True,timeout=60)
    log=p.stdout+p.stderr
    path.with_suffix(".log").write_text(log)
    require(p.returncode in (0,1) and not any(msg in log.lower() for msg in
            ("timeout","out of memory","stack overflow","unknownidentifier","unexpected token")),log[:500])
    return p.returncode,log


def success(rc,log,claims):
    require(rc==0,log[:600])
    require(log.splitlines()==[f"'{name}' depends on axioms: {deps}" for name,deps in claims],log[:600])


def check(w,unit,lemma,tag,expected_error=None,image=None,export=False):
    path=w/(tag+".lean")
    start=time.monotonic()
    std="[propext, Classical.choice, Quot.sound]"
    kernel="[propext]"
    claims=[]
    src=unit+"\n"
    if expected_error:
        # Check the question by itself, before adding even the image equality.
        path.write_text(src)
        rc,log=lean(w,path)
        require(rc==0,log[:480])
    if image is not None:
        require(len(image)>0 and len(image)%4==0,"truncated image")
        words=[int.from_bytes(image[i:i+4],"little") for i in range(0,len(image),4)]
        src+=f"theorem matchedImage : Direct.trial.words = {words} := by decide +kernel\n"
        src+="#print axioms matchedImage\n"
        claims.append(("matchedImage",kernel))
    library = (ROOT/"lean/LaserCheck/LaserCheck/EditBlock.lean").read_text()
    header, _, body = library.partition("\n")
    require(header=="import LaserCheck.EditOutcome","block proof dependency")
    src+=body+"\n"
    src+=(HERE/"Common.lean").read_text()+(HERE/(lemma+".lean")).read_text()
    if lemma=="SlideProof":
        src+="\nexample : Direct.AllEdits := Window.equivalent\n"
        src+="example : Direct.ConnectedTo Window.spec Window.expect := Window.verified\n"
        claims.extend([("Window.equivalent",std),("Window.verified",std)])
    else:
        src+="\nexample : Direct.RoutesTo Prefix.spec := Prefix.routes\n"
        src+="example : Laser.Edit.Arm.decode Direct.trial.words = some Prefix.ops := Prefix.decoded\n"
        claims.extend([("Prefix.routes",std),("Prefix.decoded",kernel)])
        if not expected_error or expected_error[0] not in ("forwarded","routes","decoded"):
            for part in ("ScanMath","ScanArm","ScanK"):
                src+="\n"+(HERE/(part+".lean")).read_text()
            claims.extend(("Prefix."+name,std) for name in ("partials","lastPixel","machine"))
            src+="\nexample : Direct.AllEdits := Prefix.equivalent\n"
            src+="example : Direct.ConnectedTo Prefix.spec Prefix.expect := Prefix.verified\n"
            claims.extend(("Prefix."+name,std) for name in
                          ("readResult","equivalent","verified"))
    path.write_text(src)
    rc,log=lean(w,path,export)
    if expected_error:
        failure=re.search(r":(\d+):\d+: error: ([^\n]*)",log)
        require(rc==1 and failure,log[:480])
        line=int(failure.group(1))
        scope=re.findall(r"^theorem (\w+)", "\n".join(src.splitlines()[:line]),re.M)
        name,kind=expected_error
        require(scope and scope[-1]==name and failure.group(2).startswith(kind),log[:600])
    else:
        success(rc,log,claims)
    print(tag,"old proof refused" if expected_error else "proved",round(time.monotonic()-start,3),"s")


def linked(w,task,export=False):
    src,graph,name,lemma = task
    if name=="slide":
        replay.columns(w)
        cases = "columns"
    else:
        build.run(w,sys.executable,APP/"jade/fixture.py")
        cases = "cases"
    try:
        log = build.run(w,os.environ["LASER"],"test-region",src,graph,"--replay",cases,
                        "--exact-body","--caller",name,"--json")
    except subprocess.CalledProcessError as failure:
        (w/(name+".json")).write_text(failure.output)
        raise ValueError(failure.output[:500]) from failure
    (w/(name+".json")).write_text(log)
    j = json.loads(log)
    unit,listing=question(w,src,graph,name)
    verify_link(w,name,j,listing)
    check(w,unit,lemma,lemma,image=(w/"image").read_bytes(),export=export)


def verify_link(w,name,j,listing):
    n,calls=(24,22) if name=="slide" else (64,62)
    require(j["cases"]==j["expected_cases"]==n and j["region_calls"]==calls,"cases or calls")
    require(j["passed"] and j["test_only"] and not j["proved"] and not j["selectable"],"trial scope")
    require(j["direct_site_checked"] and j["caller"]==name,"unverified call site")
    require(j["source_words"]==j["direct_linked_words"]==len(listing["code"]),"image length")
    require(all(j[k]==listing[k] for k in ("source_blake3","region_blake3")),"source mismatch")
    files = ["body","question","image"]
    hashes=build.run(w,w.parent/"digest",*files).splitlines()
    require(hashes==[j[k] for k in ("value_input_blake3","caller_value_input_blake3","direct_leaf_blake3")],"link mismatch")
    print(name,"body question image",*hashes)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    choice=parser.add_mutually_exclusive_group()
    choice.add_argument("--slide", type=Path)
    choice.add_argument("--scan", type=Path)
    choice.add_argument("--schedules", action="store_true")
    args=parser.parse_args()
    tasks=[SLIDE,SCAN]
    if args.slide or args.scan:
        src,_,name,lemma=SLIDE if args.slide else SCAN
        tasks=[(src,(args.slide or args.scan).resolve(),name,lemma)]
    out=args.out.resolve()
    out.mkdir()
    build.identity(out)
    digest_tool(out)
    for task in tasks:
        w=out/task[2]
        w.mkdir()
        linked(w,task)
    if args.schedules:
        for stem,task in replacements():
            w=out/stem
            w.mkdir()
            print(stem)
            linked(w,task)
