"""Compile independent mutants together. Only the changed function and its
callers differ per mutant. Every variant has its own copy of the replay
entry points, and the unchanged entries must pass in the same executable."""
import re,json
from run import run,laser,scratch

from guard_faults import faults as extra
families={
    "phase":"repeat_w4 repeat_w5",
    "guards":" ".join(tag for tag,_,_ in extra),
    "classes":"removed isolate direction canonical implicit controls checkpoint",
    "seq":"nsm arabic comma currency depth preceding neutral budget capacity",
    "css":"forced end wrap emergency sa loose digit uax nowrap ascii_punctuation",
    "visual":"visual_reset visual_order visual_seek visual_hyphen visual_capacity visual_init trailing_places",
    "embedding":"override embedding_limit isolates bracket_overflow checkpoint_depth base overflow_isolate",
    "paragraph":"first_strong pair resume compact pure page_charges",
    "projection":"projection hanging split forced_map",
    "tailor":"history words request generation cj",
}

def mutants(source,body,probes):
    # Capture complete K functions, including nested blocks. No declarations
    # are copied into the fault-specific block except actual callers.
    funcs={}
    for m in re.finditer(r"(?m)^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*",source+body):
        funcs[m[1]]=m[0]
    requires={n:set(re.findall(r"\b(\w+)\(",f)) & funcs.keys() for n,f in funcs.items()}
    def dependencies(roots):
        seen=set()
        while roots:
            n=roots.pop()
            if n not in seen:
                seen.add(n)
                roots.extend(requires[n])
        return seen

    faults={name:(old,new) for name,old,new in probes}
    assert set(faults)==set(" ".join(families.values()).split())
    result={}
    for family,names in families.items():
        tests=[n for n in funcs if n.startswith("test_te_"+family+"_") or
               n in {"test_te_bidi_limits","test_te_embedding_limits","test_te_bidi_refusal","test_te_css_request"}]
        deps=dependencies(tests.copy())
        # Reuse each recorded vector literal across all variants.
        constants=[]
        for t in tests:
            data=re.search(r'let data=(b".*")',funcs[t])
            if data:
                var="TE_VECTOR_"+t
                constants.append(f"const {var}: Slice[u8]={data[1]}")
                funcs[t]=funcs[t].replace(data[1],var)
        unit=[source,"\n".join(constants)]
        unit.extend(f for n,f in funcs.items() if n in deps and f not in source)
        for key in names.split():
            old,new=faults[key]
            changed,=[n for n in deps if old in funcs[n]]
            selected={n for n in deps if changed in dependencies([n])}
            rename=re.compile(r'\b('+'|'.join(sorted(selected))+r')(?=\()')
            for n,fn in funcs.items():
                if n not in selected: continue
                f=fn.replace(old,new) if n==changed else fn
                unit.append(rename.sub(lambda m: m[1]+"__fault_"+key,f))
        path="faults_"+family+".lsrk"
        (scratch/path).write_text("\n".join(unit))
        proc=run(laser,"test",path,"--target=native64","--native-timeout-ms","3600000","--json",probe=True)
        report=json.loads(proc.stdout)
        assert proc.returncode in (0,1) and report["entries"][0]["status"]=="complete",proc.stdout[:700]
        entry,=report["entries"]
        assert entry["path"]==path and not report["entry_errors"] and report["test_report_version"]==2
        assert all(t["status"] in {"passed","failed"} for t in entry["tests"])
        assert report["fuel_exhausted"]==0 and report["passed"]>=len(tests)
        failed=[r["test"] for r in report["failures"]]
        assert all("__fault_" in f for f in failed),failed
        for key in names.split():
            result[key]=sum(f.endswith("__fault_"+key) for f in failed)
            print(key,result[key],flush=True)
    assert all(result.values()),[k for k,v in result.items() if not v]
    return result
