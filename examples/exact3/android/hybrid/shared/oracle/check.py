"""Rebuild each shared module with its real sibling imports."""
import csv
import wide_stamp
from labels import labels
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter

root=Path.cwd()
folder=root/"shared"
oracle=folder/"oracle"
work=Path(os.environ["TMPDIR"]).resolve()
laser=os.environ["LASER"]
commands=[]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode not in ("check","audit","probe"):
    raise SystemExit("use shared/check.sh [audit|probe]")


def run(*cmd,env=None):
    text=" ".join(map(str,cmd)).replace(laser,"$LASER").replace(str(work),"$WORK").replace(str(root),"$ROOT")
    print("+",text,flush=True)
    commands.append(text)
    result=subprocess.check_output(cmd,cwd=work,text=True,env=env)
    print(result,flush=True)
    return result


def trials(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t",quoting=csv.QUOTE_NONE))


def audit(path,kind):
    relative=str(path.relative_to(root))
    archive=oracle/(path.stem+".tsv")
    recorded=trials(archive)
    if mode=="audit":
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            dst=Path(tmp)
            for name in ("shared","vendor"):
                shutil.copytree(root/name,dst/name)
            if kind in ("commits","haptics"):
                dep=Path("motion/vendor/motion/types.lsrk")
                (dst/dep).parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(root/dep,dst/dep)
                if kind=="haptics":
                    shutil.copyfile(root/"motion/gestures.lsrk",dst/"motion/gestures.lsrk")
            log=work/archive.name
            cmd=["kmutate",relative,"--root",".","--run","./shared/oracle/mutant.sh "+kind,
                 "--jobs","2","--max",str(len(recorded)),"--out",str(log)]
            if kind in wide_stamp.kinds:
                fast = "./shared/oracle/wide.sh " + kind
                cmd = ["kmutate", relative, "--root", ".", "--fast", fast,
                       "--run", fast + " full", "--jobs", "2", "--max", "40", "--out", str(log)]
            rc=subprocess.run(cmd,cwd=dst).returncode
            sample=trials(log)
            assert len(sample)==len(recorded) and rc==int(any(x['result']=="SURVIVED" for x in sample))
            recorded=sample
    assert recorded
    source=path.read_text().splitlines()
    survivors=Counter()
    for trial in recorded:
        assert trial["file"]==relative
        assert trial["source"]==source[int(trial["line"])-1].strip()
        assert trial["result"] in ("refused","SURVIVED")
        if trial["result"]=="SURVIVED":
            survivors[key(trial)]+=1
    assert survivors==Counter(key(x) for x in reasons if x["file"]==relative), survivors
    missed=sum(survivors.values())
    return dict(tried=len(recorded),refused=len(recorded)-missed,equivalent=missed)


def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))


modules={}


def build(kind,compare):
    assert kind not in modules, kind
    for file in folder.glob("*.lsrk"):
        shutil.copyfile(file,work/file.name)
    shutil.copyfile(root/"vendor/base/order.lsrk",work/"order.lsrk")
    src=(folder/(kind+"_api.lsrk")).read_text()
    if kind=="invokers":
        header,body=src.split("\n",1)
        src=header+", ah_invokers_find, ah_invokers_room\n"+body
    if kind=="packets":
        header,body=src.split("\n",1)
        src=header+", ah_packets_fit\n"+body
    if kind=="aborted":
        header,body=src.split("\n",1)
        src=header+", ah_aborts_room\n"+body
    if kind=="traversal":
        header,body=src.split("\n",1)
        src=header+", ah_traversal_room\n"+body
    if kind=="active":
        header,body=src.split("\n",1)
        src=header+", ah_slots_room\n"+body
    if kind=="names":
        header,body=src.split("\n",1)
        src=header+", ah_names_plan\n"+body
    if kind in ("commits","haptics"):
        from motiontype import declaration
        header,body=src.split("\n",1)
        src=header+"\n"+declaration(root,kind,True)+body
    if kind=="arm":
        from deadline import declaration
        header,body=src.split("\n",1)
        src=header+"\n"+declaration(root)+body
    if kind=="error":
        header,body=src.split("\n",1)
        src=header+"\n"+labels(root)+body
    (work/"cases.lsrk").write_text(src+"\n"+(oracle/(kind+".lsrk")).read_text())
    out=run(laser,"test","cases.lsrk")
    passed,total=map(int,re.search(r"(\d+)/(\d+) passed",out).groups())
    assert passed==total>0 and "Native -O3 == ASan/UBSan == Pilot" in out
    lean={}
    for target,args in (("native",["--static-lib","libsets.a","--emit-abi","abi"]),
                        ("wasm32",["--target=wasm32","-o","cases.wasm"])):
        out=run(laser,"build","cases.lsrk","--release","--lean",*args)
        a,n=map(int,re.search(r"(?:LEAN |^  )(\d+)/(\d+)(?=\)| CheckIr sites approved by Lean)",out,re.M).groups())
        lean[target]=dict(approved=a,residual=n-a)
    wasm=int(run("node",oracle/"tests.js"))
    assert wasm==passed
    run("rustc","--edition=2021","-O",oracle/compare,"-L",".","-l","static=sets","-o","compare",
        env=dict(os.environ,AH_ABI=str(work/"abi")))
    modules[kind]=dict(tests=passed,wasm=wasm,lean=lean)
    return modules[kind],list(map(int,run("./compare").split()))

nodes,(n,short,clears,growths)=build("nodes","compare.rs")
assert n>=1000000 and min(short,clears,growths)>0
nodes["native"]=dict(comparisons=n,short=short,clears=clears,growths=growths)
frame,(n,short,cancelled,growths,repeated)=build("frame","frame_compare.rs")
assert n>=1000000 and min(short,cancelled,growths,repeated)>0
frame["native"]=dict(comparisons=n,short=short,cancelled=cancelled,growths=growths,repeated=repeated)
error,(n,short,kinds)=build("error","error_compare.rs")
assert n>=1000000 and short>0 and kinds==79
error["native"]=dict(comparisons=n,short=short,kinds=kinds)
rows,(n,erased,clears,growths,empty)=build("rows","rows_compare.rs")
assert n>=1000000 and min(erased,clears,growths,empty)>0
rows["native"]=dict(comparisons=n,erased=erased,clears=clears,growths=growths,empty=empty)
modal,(n,repeated,retirements,growths)=build("modal","modal_compare.rs")
assert n>=1000000 and min(repeated,retirements,growths)>0
modal["native"]=dict(comparisons=n,repeated=repeated,retirements=retirements,growths=growths)
accent,(n,clears,removed,growths,replaced)=build("accent","accent_compare.rs")
assert n>=1000000 and min(clears,removed,growths,replaced)>0
accent["native"]=dict(comparisons=n,clears=clears,removed=removed,growths=growths,replaced=replaced)
handle,(n,accepted,missing,negative)=build("handle","handle_compare.rs")
assert n>=1000000 and min(accepted,missing,negative)>0
handle["native"]=dict(comparisons=n,accepted=accepted,missing=missing,negative=negative)
paragraph,(n,hits,misses,stale,failures)=build("paragraph","paragraph_compare.rs")
assert n>=1000000 and hits+misses==n and min(hits,misses,stale,failures)>0
paragraph["native"]=dict(comparisons=n,hits=hits,misses=misses,stale=stale,failures=failures)
names,(n,replaced,clears,growths,empty)=build("names","names_compare.rs")
assert n>=1000000 and min(replaced,clears,growths,empty)>0
names["native"]=dict(comparisons=n,replaced=replaced,clears=clears,growths=growths,empty=empty)
faces,(n,resets,full,drops,duplicates)=build("faces","faces_compare.rs")
assert n>=1000000 and min(resets,full,drops,duplicates)>0
faces["native"]=dict(comparisons=n,resets=resets,full=full,drops=drops,duplicates=duplicates)
flags,(n,short,retired,empty)=build("flags","flags_compare.rs")
assert n>=1000000 and min(short,retired,empty)>0
flags["native"]=dict(comparisons=n,short=short,retired=retired,empty=empty)
retained,(n,same,growth,empty)=build("retained","retained_compare.rs")
assert n>=1000000 and min(same,growth,empty)>0
retained["native"]=dict(comparisons=n,same=same,growth=growth,empty=empty)
visits,(n,short,clears,rejected)=build("visits","visits_compare.rs")
assert n>=1000000 and min(short,clears,rejected)>0
visits["native"]=dict(comparisons=n,short=short,clears=clears,rejected=rejected)
loans,(n,missing,refused,failed,published)=build("loans","loans_compare.rs")
assert n>=1000000 and refused+failed+published==n and min(missing,refused,failed,published)>0
loans["native"]=dict(comparisons=n,missing=missing,refused=refused,failed=failed,published=published)
pending,(n,cancelled,frames,empty)=build("pending","pending_compare.rs")
assert n>=1000000 and min(cancelled,frames,empty)>0
pending["native"]=dict(comparisons=n,cancelled=cancelled,frames=frames,empty=empty)
arm,(n,missing,stale,released,nan)=build("arm","arm_compare.rs")
assert n>=1000000 and min(missing,stale,released,nan)>0
arm["native"]=dict(comparisons=n,missing=missing,stale=stale,released=released,nan=nan)
clock,(n,wide,recent,other)=build("clock","clock_compare.rs")
assert n>=1000000 and min(wide,recent,other)>0
clock["native"]=dict(comparisons=n,wide=wide,recent=recent,other=other)
packets,(n,missing,retired,growth)=build("packets","packets_compare.rs")
assert n>=1000000 and min(missing,retired,growth)>0
packets["native"]=dict(comparisons=n,missing=missing,retired=retired,growth=growth)
aborted,(n,drains,ignored,growth)=build("aborted","aborted_compare.rs")
assert n>=1000000 and min(drains,ignored,growth)>0
aborted["native"]=dict(comparisons=n,drains=drains,ignored=ignored,growth=growth)
invokers,(n,detached,repeats,growth)=build("invokers","invokers_compare.rs")
assert n>=1000000 and min(detached,repeats,growth)>0
invokers["native"]=dict(comparisons=n,detached=detached,repeats=repeats,growth=growth)
measurer,(n,created,failed,cleanup)=build("measurer","measurer_compare.rs")
assert n>=1000000 and min(created,failed,cleanup)>0
measurer["native"]=dict(comparisons=n,created=created,failed=failed,cleanup=cleanup)
envguard,(n,borrowed,attached,failed)=build("envguard","envguard_compare.rs")
assert n>=1000000 and min(borrowed,attached,failed)>0
envguard["native"]=dict(comparisons=n,borrowed=borrowed,attached=attached,failed=failed)
traversal,(n,popped,withheld,growth)=build("traversal","traversal_compare.rs")
assert n>=1000000 and min(popped,withheld,growth)>0
traversal["native"]=dict(comparisons=n,popped=popped,withheld=withheld,growth=growth)
drive,(n,advances,observed,framed,refused)=build("drive","drive_compare.rs")
assert n>=1000000 and min(advances,observed,framed,refused)>0
drive["native"]=dict(comparisons=n,advances=advances,observed=observed,framed=framed,refused=refused)
binding,(n,accepted,seeded,named)=build("binding","binding_compare.rs")
assert n>=1000000 and min(accepted,seeded,named)>0
binding["native"]=dict(comparisons=n,accepted=accepted,seeded=seeded,named=named)
commits,(n,starts,drops,reordered,growth)=build("commits","commits_compare.rs")
assert n>=1000000 and min(starts,drops,reordered,growth)>0
commits["native"]=dict(comparisons=n,starts=starts,drops=drops,reordered=reordered,growth=growth)
haptics,(n,posted,drains,removed)=build("haptics","haptics_compare.rs")
assert n>=1000000 and min(posted,drains,removed)>0
haptics["native"]=dict(comparisons=n,posted=posted,drains=drains,removed=removed)
appslot,(n,ready,failed,opened)=build("appslot","appslot_compare.rs")
assert n>=1000000 and min(ready,failed,opened)>0
appslot["native"]=dict(comparisons=n,ready=ready,failed=failed,opened=opened)
wakebox,(n,created,cleared,methods)=build("wakebox","wakebox_compare.rs")
assert n>=1000000 and min(created,cleared,methods)>0
wakebox["native"]=dict(comparisons=n,created=created,cleared=cleared,methods=methods)
hook,(n,bridge,kept,rejected)=build("hook","hook_compare.rs")
assert n>=1000000 and min(bridge,kept,rejected)>0
hook["native"]=dict(comparisons=n,bridge=bridge,kept=kept,rejected=rejected)
active,(n,inserted,replaced,removed)=build("active","active_compare.rs")
assert n>=1000000 and min(inserted,replaced,removed)>0
active["native"]=dict(comparisons=n,inserted=inserted,replaced=replaced,removed=removed)
continuations,(n,resumed,direct,absent)=build("continuations","continuations_compare.rs")
assert n>=1000000 and min(resumed,direct,absent)>0
continuations["native"]=dict(comparisons=n,resumed=resumed,direct=direct,absent=absent)
scripts,(n,kept,rejected,empty)=build("scripts","scripts_compare.rs")
assert n>=1000000 and min(kept,rejected,empty)>0
scripts["native"]=dict(comparisons=n,retained=kept,rejected=rejected,empty=empty)
sequences,(n,skipped,decoded,accepted)=build("sequences","sequences_compare.rs")
assert n>=1000000 and min(skipped,decoded,accepted)>0
sequences["native"]=dict(comparisons=n,skipped=skipped,decoded=decoded,accepted=accepted)
exchanges,(n,queued,released,refused)=build("exchanges","exchanges_compare.rs")
assert n>=1000000 and min(queued,released,refused)>0
exchanges["native"]=dict(comparisons=n,queued=queued,released=released,refused=refused)
shaper,(n,resets,requests,absent)=build("shaper","shaper_compare.rs")
assert n>=1000000 and min(resets,requests,absent)>0
shaper["native"]=dict(comparisons=n,resets=resets,faces=requests,absent=absent)
for kind, counters in (
        ("chunks", ("split", "wide", "short")),
        ("issue", ("later_slot", "wide", "consumed")),
        ("dispatch", ("revoked", "sent", "skipped")),
        ("outbound", ("removed", "skipped", "found")),
        ("rollover", ("inserted", "replaced", "overflows"))):
    record, (n, *values) = build(kind, kind + "_compare.rs")
    assert n >= 1000000 and len(values) == len(counters) and min(values) > 0
    record["native"] = dict(comparisons=n, **dict(zip(counters, values)))
if mode=="probe":
    sys.exit(0)
assert wide_stamp.current(root) == json.loads((oracle/"wide_stamp.json").read_text())
reasons=trials(folder/"mutation-survivors.tsv")
assert all(x["reason"].strip() for x in reasons)
mechanical={file.name:audit(file,file.stem.split("_")[0]) for file in sorted(folder.glob("*.lsrk"))}
expected={file.stem.removesuffix("_api") for file in folder.glob("*_api.lsrk")}
assert modules.keys()==expected, modules.keys() ^ expected
for name,item in modules.items():
    assert item["tests"]==item["wasm"]>0 and item["native"]["comparisons"]>=1000000, name
report=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],**modules,
            mechanical=mechanical,fresh=mode=="audit",commands=commands)
(work/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
