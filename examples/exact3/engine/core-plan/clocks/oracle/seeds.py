"""Run focused mutations once and verify their exact inputs on subsequent checks."""
import hashlib
import json
import os
from pathlib import Path
from mutant import OPS, examples, execute, source
from pins import pins
from survivors import digest, inputs

SEEDS = {
        "audit M1 countdown": ("let grows=fmt==2 and", "let grows=fmt<=3 and"),
        "audit M4 datetime": ("rows[p+11]!=rows[p+3] or ", ""),
        "audit M6 NaN": ("return a==a or b==b","return a==a and b==b"),
        "audit M12 interval": ("CP_CLOCKS_CHANGE)!=0 and ms==0", "CP_CLOCKS_CHANGE)!=0 and ms<=1"),
        "audit M20 width": ("if n>48:", "if n>27:"),
        "checked candidate": ("status==3 or status==4", "status!=3 or status==4"),
        "key kind": ("if a!=b: return false", "if a!=b: return true"),
        "step mask": ("if flags>31 or not cp_clocks_valid(slot): return 1\n\tlet nominal", "if flags>=31 or not cp_clocks_valid(slot): return 1\n\tlet nominal"),
        "gate selection": ("gate_tag==3 and gate_bits==1", "gate_tag==3 and gate_bits==0"),
        "invoke restore": ("frame[3]=frame[1]", "frame[3]=0"),
        "prune": ("if not live:\n\t\t\tif not cp_clocks_erase", "if live:\n\t\t\tif not cp_clocks_erase"),
        "retired generation": ("if not live:\n\t\treturn cp_live_times_write", "if live:\n\t\treturn cp_live_times_write"),
        "publish": ("if effects[0]!=0: return 11", "if effects[0]==0: return 11"),
        "frame order": ("*1000.0/60.0", "*(1000.0/60.0)"),
        "key zero": ("f64_from_bits(bits)==0.0", "f64_from_bits(bits)!=0.0"),
        "rearm phase": ("var next=done+interval", "var next=done-interval"),
        "wait priority": ("rows[p+2]!=4", "rows[p+2]==4"),
        "gate change": ("next=change", "next=now"),
        "instant bound": ("dt<=253402300799999.0", "dt<253402300799999.0"),
        "midnight": ("rem>=86400000.0", "rem>86400000.0"),
        "width": ("c=48+digit", "c=49+digit"),
        "relative deadline": ("u32_to_f64(lo-1)", "u32_to_f64(lo)"),
        "due equality": ("f64_from_bits(rows[p+7])<=at", "f64_from_bits(rows[p+7])<at"),
        "unordered deadline": ("not (f64_from_bits(rows[p+7])<=at)", "f64_from_bits(rows[p+7])>at"),
        "epoch": ("cp_clocks_changed(x: a[0], y: b[0]) or ", ""),
        "offset": ("cp_clocks_changed(x: a[1], y: b[1]) or ", ""),
        "NaN payload": ("return a==a or b==b", "return true"),
        "NaN minimum": ("best!=best or ", ""),
        "signed minimum": ("rows[p+7]>due[0]", "rows[p+7]<due[0]"),
        "sticky bit": ("(k>>1)|(k&1)", "k>>1"),
        "overflow weekday": ("(days+%4)%7", "(days%7+4)%7"),
        "prefix": ("changed and not prefix", "changed"),
        "shape growth": ("shape>rows[p+10]", "shape>=rows[p+10]"),
        "unreserved tag clear": ("if rows[p+9]!=0:\n\t\t\t\tlet _=cp_clocks_emit", "if true:\n\t\t\t\tlet _=cp_clocks_emit"),
        "lost reservation": ("if rows[p+9]!=0:\n\t\t\t\tlet _=cp_clocks_emit", "if false:\n\t\t\t\tlet _=cp_clocks_emit"),
        "exact context buffer": ("+1>as_u64(text.len)", "+1>=as_u64(text.len)"),
        "tag loss": ("if rows[p+1]==0:", "if rows[p+1]!=0:"),
        "context chunk": ("not a.eq_at(0,b)", "false"),
        "boot diagnostic": ('b"timer boot: "', 'b"timer Boot: "'),
        "direct subscription": ("if ids[i]==id: return i", "if ids[i]!=id: return i"),
        "presence": ("rows[p+8]!=0", "rows[p+8]==0"),
    }

def hashes(pin):
    files=[Path(__file__), *Path("oracle/regressions").glob("*.lsrk")]
    return inputs(pin["compiler"]) | {str(p.name):digest(p) for p in files}


def cases():
    impl=source()
    vectors=Path("oracle/vectors.tsv").read_text()
    tests={m:examples(vectors,m) for m in OPS}
    tests["all"]=examples(vectors,None)
    return impl,tests


def seed(impl, name):
    old,new=SEEDS[name]
    assert impl.count(old)==1, name
    module,=[m for m in OPS if old in Path(m+".lsrk").read_text()]
    mutated=impl.replace(old,new)
    return module,mutated,hashlib.sha256(mutated.encode()).hexdigest()


def verify_seeds(pin):
    path=Path("seeds.json")
    record=json.loads(path.read_text())
    assert record["inputs_sha256"]==hashes(pin), "stale targeted mutations, run python3 -B oracle/seeds.py"
    assert record["compiler"]==pin["compiler"] and record["exact3"]==pin["exact3"]
    impl,tests=cases()
    assert set(record["faults"])==set(SEEDS)
    for name,row in record["faults"].items():
        module,_,sha=seed(impl,name)
        assert module==row["module"] and row["sha256"]==sha
        assert row["stage"] in (module,"all") and row["exit"]>0
        assert "pub fn "+row["failed_test"]+"(" in tests[row["stage"]]
    print(f"verified {len(SEEDS)} targeted refusals",flush=True)
    return dict(refused=len(SEEDS),manifest_sha256=digest(path))


if __name__=="__main__":
    pin=pins(Path(os.environ["RUST_TREE"]),os.environ["LASER"])
    impl,tests=cases()
    for name in SEEDS:
        seed(impl,name)
    results={}
    for module,body in tests.items():
        assert execute(impl,body)[1]==0,module
    for name in SEEDS:
        module,mutated,sha=seed(impl,name)
        for stage in (module,"all"):
            names,status=execute(mutated,tests[stage])
            if status:
                results[name]=dict(module=module,sha256=sha,stage=stage,exit=status,failed_test=names[status-1])
                print(name,stage,names[status-1],flush=True)
                break
        else:
            raise RuntimeError(f"survived: {name}")
    record=dict(**pin,inputs_sha256=hashes(pin),controls=list(tests),faults=results)
    Path("seeds.json").write_text(json.dumps(record,indent=2)+"\n")
    verify_seeds(pin)
