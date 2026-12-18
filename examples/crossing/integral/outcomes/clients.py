"""Check the real K clients above three independently checked private leaf links."""
import argparse
import ast
import json
import os
from pathlib import Path
import re
import time
from run import HERE, SCAN, build, digest_tool, lean, linked, replacements, require, success

# @ref LLP 0049.014.003#revision — no edits to the client proofs for other schedules.
CLIENTS = "construct,query"
PROOF = ("Image","Construction","Consumer")
MUTATIONS = [
    ("first","head[i]=a","head[i]=b","firstStep"),
    ("cut","cut=start*%4","cut=start*%3","stepRun"),
    ("previous","left.tail(cut-%stride)","left.tail(cut)","stepRun"),
    ("reject","x0>x1","x0>=x1","areaResult"),
    ("offset","+%x1-%1","+%x1-%2","indices"),
    ("subtract","s=s-%table[j]","s=s+%table[j]","evaluate"),
]


def witness(w,ext,tag):
    path=w/("Probe"+tag+".lean")
    path.write_text("import ScanProof\n"+ext+(HERE/"clients/Witness.lean").read_text())
    rc,log=lean(w,path)
    require(rc==0,log[:200])
    result=ast.literal_eval(log)
    print(tag,result)
    return result


def extra(w,src,task):
    _,graph,name,_=task
    unit=build.run(w,os.environ["LASER"],"query","region",src,graph,"--value-input",
                   "--caller",name,"--clients",CLIENTS)
    prefix=(w/"question").read_text()
    require(unit.startswith(prefix+"\n"),"guarded question changed")
    return unit[len(prefix):]


def private_call(w,task):
    src,graph,name,_=task
    parent=json.loads((w/(name+".json")).read_text())
    log=build.run(w,os.environ["LASER"],"test-region",src,graph,"--replay","images",
                  "--exact-body","--caller","construct","--json")
    (w/"construct.json").write_text(log)
    j=json.loads(log)
    verify_parent(j,parent)
    print("construct matched source, graph, leaf question and linked body",j["direct_leaf_blake3"])
    return j["direct_leaf_blake3"]


def verify_parent(j,parent):
    require(j["caller"]=="construct" and j["cases"]==j["expected_cases"]==10,"constructor")
    require(j["passed"] and j["test_only"] and not j["proved"] and not j["selectable"],"scope")
    require(j["direct_site_checked"] and j["region_calls"]==38,"site or count")
    for k in ("source_blake3","region_blake3","value_input_blake3","direct_leaf_blake3",
              "source_words","direct_linked_words"):
        require(j[k]==parent[k],k)


def client_proof(w,task):
    linked(w,task,export=True)
    identity=private_call(w,task)
    extension=extra(w,task[0],task)
    (w/"extension").write_text(extension)
    proof="\n".join((HERE/"clients"/(stem+".lean")).read_text() for stem in PROOF)
    path=w/"Clients.lean"
    path.write_text("import ScanProof\n"+extension+proof)
    start=time.monotonic()
    rc,log=lean(w,path)
    claims=[("Table.oneSite","[propext]")]
    claims.extend(("Table."+k,"[propext, Quot.sound]") for k in ("makerArgs","readerArgs"))
    claims+=[("Table."+k,"[propext, Classical.choice, Quot.sound]") for k in ("build","inspect","through","application","inhabited")]
    success(rc,log,claims+[("Table.profiles","[propext]")])
    print("clients proved",round(time.monotonic()-start,3),"s")
    return identity,(extension,proof)


def changed_clients(w,ext,proof):
    source=SCAN[0].read_text()
    require(witness(w,ext,"base")==[1,69,0],"mixed image")
    examples={"first":[3,69,0],"cut":[-1]*3,"previous":[-2]*3,
              "reject":[1,69,2**64-1],"offset":[-1,63,0],"subtract":[1,99,0]}
    parent=json.loads((w/"extend.json").read_text())
    child=json.loads((w/"construct.json").read_text())
    for key in ("source_blake3","region_blake3","value_input_blake3","direct_leaf_blake3",
                "source_words","direct_linked_words"):
        try:
            verify_parent({**child,key:""},parent)
        except ValueError as error:
            require(str(error)==key,str(error))
        else:
            raise ValueError("accepted stale "+key)
    for tag,old,new,obligation in MUTATIONS:
        require(source.count(old)==1,old)
        src=w/(tag+".lsrk")
        src.write_text(source.replace(old,new))
        changed=extra(w,src,SCAN)
        require(changed!=ext,"client change ignored")
        require(witness(w,changed,tag)==examples[tag],"changed witness")
        path=w/(tag+".lean")
        question="import ScanProof\n"+changed
        path.write_text(question+proof)
        rc,log=lean(w,path)
        error=re.search(r"^"+re.escape(path.name)+r":(\d+):\d+: error: ([^\n]*)",log,re.M)
        require(rc==1 and error,log[:400])
        before="\n".join((question+proof).splitlines()[:int(error.group(1))])
        scope=re.findall(r"^(?:theorem (\w+)|(?:def |structure |inductive |example |#|end |namespace ))",before,re.M)
        require(scope,"no enclosing declaration")
        actual=scope[-1]
        print(tag,actual,error.group(2)[:100])
        expected={"first":"Tactic `assumption` failed","cut":"Tactic `rewrite` failed",
                  "previous":"Tactic `rfl` failed","reject":"omega could not prove",
                  "offset":"unsolved goals","subtract":"Tactic `rfl` failed"}
        require(actual==obligation and error.group(2).startswith(expected[tag]),log[:400])


def run(out,controls):
    out.mkdir()
    build.identity(out)
    digest_tool(out)
    trials=[("tree",SCAN)]+[(k,t) for k,t in replacements() if t[2]==SCAN[2]]
    require([s for s,_ in trials]==["tree","early","rebound"],"missing scan schedules")
    first=None
    seen=set()
    for stem,task in trials:
        print(stem)
        w=out/stem
        w.mkdir()
        identity,current=client_proof(w,task)
        require(identity not in seen,"duplicate linked image")
        seen.add(identity)
        if first is None:
            first=current
        require(current==first,"client extension or proof changed")
    if controls:
        changed_clients(out/"tree",*first)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out",type=Path)
    parser.add_argument("--controls",action="store_true")
    args=parser.parse_args()
    run(args.out.resolve(),args.controls)
