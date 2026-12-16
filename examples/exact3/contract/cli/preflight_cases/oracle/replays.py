import hashlib, json, re, os
from check import run, src, work, replay, laser
from fixtures import test, lexical, manifests, wasm, read_vectors
from mutate import sweep

def controls():
    allowed=set()
    for line in (src/"mutation-survivors.tsv").read_text().splitlines()[1:]:
        file,no,old,new,reason=line.split("\t")
        assert reason
        allowed.add((file,no,old,new))
    results={}
    observed=set()
    for name in ["order","turn"]:
        result=sweep(name)
        rows=[line.split("\t") for line in result["out"][1:]]
        assert rows and all(r[5] in ("refused","SURVIVED") for r in rows)
        for r in rows:
            if r[5]=="SURVIVED": observed.add((r[0],r[1],r[3],r[4]))
        results[name]={"compiler":result["compiler"],"sha256":result["hash"],"total":len(rows),
                       "refused":sum(r[5]=="refused" for r in rows)}
    assert allowed==observed,(allowed,observed)
    return results

def replays(vectors,evidence):
    # A cached sweep can rebuild its own smaller replay. Generate the
    # complete order tests afterwards for both native and Wasm.
    evidence["mutations"]=controls()
    (work/"stages.lsrk").write_text((src/"turn.lsrk").read_text()+"\n"+(src/"oracle/turn_tests.lsrk").read_text())
    counts={"stages":test("stages",2),"replay":replay(vectors),
            "manifests":test("manifests",manifests(vectors)),
            "lexical":test("lexical",lexical(vectors))}
    evidence["three_arm_tests"]=counts
    evidence["wasm"]={}
    for name,count in counts.items():
        passed=wasm(name,count)
        assert passed==count
        log=(work/(name+".wasm.log")).read_text()
        ok,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        evidence["wasm"][name]=dict(passed=passed,approved=ok,residual=total-ok)
    print("All builds",sum(counts.values()),flush=True)

if __name__=="__main__":
    results={}
    replays(read_vectors(work/"clean.jsonl"),results)
    print(results)
