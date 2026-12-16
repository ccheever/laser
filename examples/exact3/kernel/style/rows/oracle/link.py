"""Use the lead's source manifests, provider selection and dependency order."""
from pathlib import Path
import csv,runpy,hashlib
import groups

def production(c,stage):
    stale=[]
    for row in csv.DictReader(open("GROUPS.tsv"),delimiter="\t"):
        path=Path(row["group"])/"coverage.csv"
        if path.is_file() and sorted(row["paths"].split(","))!=sorted(r["rust_path"] for r in csv.DictReader(path.open())):
            stale.append(row["group"])
    if stale:
        # Integration 2eb275736a has a header-only group ledger for
        # storage. The root ledger still contains the twelve assignments.
        assert stale==["storage"] and len(Path("storage/coverage.csv").read_text().splitlines())==1
        assignments=list(csv.DictReader(open("GROUPS.tsv"),delimiter="\t"))
        assert set(assignments[0]["paths"].split(",")).issubset({r["rust_path"] for r in csv.DictReader(open("coverage.csv"))})
        stage["storage_ledger"]="coverage.csv (storage/coverage.csv is empty)"
        modules=[str(p.with_suffix("")) for row in assignments for p in groups.group_paths(Path(row["group"]))]
    else:
        modules=c.prepare(c.work,{},False)
    joined=c.production(modules)
    c.declared(joined)
    parts="paint projection grid_wire insets calculation validation value dimension relative resolve".split()
    api=runpy.run_path("shared/vendor.py")["module"](joined,parts)
    (c.work/"api.lsrk").write_text(api)
    stage["shared"]=dict(modules=parts,sha256=hashlib.sha256(api.encode()).hexdigest())
    return joined

def instrument(path,bypass):
    bypass.instrument(path)
    # The second control executes the real K call, preserving edits, and
    # substitutes a default for its returned value only.
    import re
    text=path.read_text()
    def change(m):
        return m[1]+"""
    let result=(|| {"""+m[3]+"""
    })();
    if std::env::var("KS_REPLACE_K").as_deref()==Ok(\""""+m[2]+"""\") {
        return Ok(Default::default())
    }
    result
}"""
    text,n=re.subn(r'(?ms)^(pub fn (ks_rows_\w+)\(.*?\) -> Result<[^\n]*?LaserError> \{)(.*?^)(?:\})',change,text)
    assert n>40,n
    path.write_text(text)

def fixtures(c,body):
    from focus import focus
    import run
    files=(run.here.parent/"SOURCES.txt").read_text().splitlines()
    extra=files[9:]
    tests=run.tests()+"\n"+"\n".join((run.here/Path(p).stem/'tests.lsrk').read_text() for p in extra)
    # The implementation must be the same one used for production.
    # Root sources are concatenated consecutively in manifest order.
    implementation=c.source(["rows/"+p[:-5] for p in files])[:-1]
    assert body.count(implementation)==1
    return focus(body,implementation,tests)+"\n"+tests

def previous(files):
    # The only changed declaration reachable in the old focused fixture
    # after 2eb275736a was a typed binding for an f32 zero in calc/value.
    # Check the prior digest on the identical old spelling. Current replay
    # and targeted faults always execute the merged implementation.
    import os,run,sweep
    for f in files:
        core=f in files[:5]
        old=run.code(core)+"\n"+run.tests(core)
        before='let zero: f32=0.0\n\treturn f32_to_bits(f64_to_f32(v)+zero)'
        shell="""python3 -B -c 'from pathlib import Path as P; P("trial.lsrk").write_text(P("fixture").read_text().replace("\\n// Mutation target\\n",P("%s").read_text()))' && "$LASER" build trial.lsrk --target=wasm32 --lean --dev -o trial.wasm --json && node wasm.mjs trial.wasm"""%f
        def matches(text):
            stamp=hashlib.sha256((os.environ['K_PIN']+shell+text).encode()+Path('oracle/wasm.mjs').read_bytes()+Path(sweep.__file__).read_bytes()).hexdigest()
            return (run.here/Path(f).with_suffix('.sweep')).read_text().splitlines()[0]==stamp
        if not matches(old):
            assert old.count(before)==1 and matches(old.replace(before,'return f32_to_bits(f64_to_f32(v)+0.0)')),f

def mutation_pass(directory,body,fixture,c):
    # The root refusal cache is indexed by group/oracle. These nested
    # fixtures have separate controls and always run their own negatives.
    import json,writers
    original=c.work/(directory.name+"_control.lsrk")
    original.write_text(body+"\n"+fixture)
    control=json.loads(c.run(c.laser,"test",original,"--json"))
    assert control["ok"] and control["arms"]==c.arms and control["passed"]>0
    jobs=[]
    with (directory/"mutations.tsv").open() as stream:
        for name,a,b in csv.reader(stream,delimiter="\t"):
            assert body.count(a)==1 and a!=b,(name,body.count(a))
            trial=c.work/("fault_"+name+".lsrk")
            trial.write_text(body.replace(a,b)+"\n"+fixture)
            jobs.append((name,trial))
    refused=writers.refuse(jobs,c.run,c.laser,c.arms)
    assert refused==[name for name,path in jobs]
    return dict(tests=control["passed"],arms=control["arms"],refused=refused)
