"""Always retain both outcomes, including the failing opt-in measurements."""
import csv,json,os,platform,re,subprocess,sys
from pathlib import Path
w=Path(os.environ["CC_WORK"])
root=Path(os.environ["RUST_TREE"])
crate=root/"engine/core-cost"
coverage=list(csv.DictReader(open("coverage.csv")))
pinned={str(p.relative_to(root)):len(p.read_bytes().splitlines()) for p in crate.rglob("*.rs")}
assert len(coverage)==len(pinned)
assert {row["rust_path"]:int(row["rust_lines"]) for row in coverage}==pinned
for row in coverage:
    assert all(Path(path).is_file() for path in row["k_paths"].split())
# Count candidate consumers including workspace aliases. At this pin the
# only manifest mentioning the package is its own declaration.
consumers=[str(p.relative_to(root)) for p in root.rglob("Cargo.toml")
           if p.parent!=crate and "exact-core-cost" in p.read_text(errors="replace")]
def lines(p):return (w/p).read_text().splitlines()
def matches(p,pattern):return [s for s in lines(p) if re.search(pattern,s)]
def suite(p):
    rows=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',(w/p).read_text())
    assert rows,p
    return dict(zip(('passed','failed','ignored'),map(lambda a:sum(map(int,a)),zip(*rows))))
faults={}
for f in Path("modules").read_text().split():
    if f.startswith('vendor/'):continue
    report=list(csv.DictReader(open(w/(f+'.tsv')),delimiter='\t'))
    faults[f]=dict(seeded=len(report),refused=sum(r['result']=='refused' for r in report),
                   survived=[r['line'] for r in report if r['result']=='SURVIVED'])
log={}
failed=False
for mode in ('reference','adapter'):
    result=suite(mode+'.log')
    supplemental=matches(mode+'.log',r'Running tests/cc_')
    if supplemental:
        result['supplemental']=suite(mode+'.portable')
        for key in ('passed','failed','ignored'):
            result[key]-=result['supplemental'][key]
    log[mode]=dict(suite=result,examples=lines(mode+'.examples'),profile=lines(mode+'.held'),debug_edges=lines(mode+'.cc_edges'),release_edges=lines(mode+'.release_edges'))
    for test in ('counted','table','heap'):
        label=mode+'.'+test
        code=int((w/(label+'.exit')).read_text())
        failed|=code!=0
        detail=matches(label+'.log',r'^(LAW |CORE a note|test notes_memory_by_phase .*PHASE |PHASE |7 laws|assertion |  left:| right:|test .*FAILED|    \w+$|test result:|error:)')
        log[mode][test]=dict(exit=code,counts=suite(label+'.log'),output=detail)
counted=matches('reference.counted.log','^COUNTED ')
assert counted and counted==matches('adapter.counted.log','^COUNTED ')
table=matches('reference.table.log','^(TABLE |LAW )')
assert table==matches('adapter.table.log','^(TABLE |LAW )')
vectors=Path('oracle/vectors.txt').read_text().splitlines()
assert len(vectors)==len(lines("adapter.cc_vectors"))
assert len(table)>0 and len(lines("reference.cc_harvest"))>0
law_cells=matches("reference.laws","^CELL ")
plans=matches("reference.laws","^PLAN ")
assert law_cells and plans
assert (w/"reference.laws").read_bytes()==(w/"adapter.laws").read_bytes()
data=dict(coverage_files=len(pinned),coverage_lines=sum(pinned.values()),rust_pin=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],host=platform.platform(),
          rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
          rung1=dict(base=lines("vendor"),commands=["python3 oracle/vendor.py","laser build library.lsrk --release --lean --emit-abi abi","laser build library.lsrk --release --lean --target=wasm32 -o library.wasm"],
                     lean=matches('build','CheckIr sites')[0].strip(),wasm=lines('wasm')[0]),
          rung2=dict(audit_mutants=lines("audit"),commands=["python3 oracle/audit.py","rustc --edition 2021 oracle/grid.rs","rustc --edition 2021 source.rs","bash oracle/build_trace.sh","bash oracle/generated.sh","bash oracle/integrate.sh","bash oracle/observe.sh reference","laser test replay.lsrk","laser build wtests.lsrk --target=wasm32 --release --lean","node oracle/wasm.js tests.wasm","bash oracle/km.sh $(grep -v vendor modules)"],
                     build_effects=len(lines('build.trace')),launches=len(lines('launch.trace')),products=len(lines('products.trace')),turn_names=len(lines('turns.trace')),grid=len(lines('grid.tsv')),source=len(lines('source.tsv')),generated=lines('gen')+lines('domain'),
                     vectors={key:sum(line.startswith(key+' ') for line in vectors) for key in ['row','result','schedule','marks','delta','phase']},
                     distinct_brackets=len(lines('reference.cases')),groups=len(lines('reference.events')),matched_judge_output_lines=len(lines('reference.cc_harvest')),actions=len(lines('reference.cc_trace')),
                     kmutate=faults,grid_mutant=matches('fault','FAIL test_cc_grid')[0].strip(),
                     tests=matches('test','3-arm parity')[0].split(': ')[-1],wasm=lines('wasm-tests')[-1]),
          rung3=dict(commands=["cargo test --offline --locked --no-fail-fast -p exact-core-cost --tests -- --test-threads=1","bash oracle/observe.sh adapter","bash oracle/extra.sh {reference,adapter}","bash oracle/hold.sh {reference,adapter}","bash oracle/heap.sh","bash oracle/examples.sh {reference,adapter}","python3 oracle/bypass.py","python3 oracle/laws.py"],
                     runs=log,matched_law_inputs=len(law_cells),product_plans=plans,
                     law_refusals=matches("reference.laws","^REFUSAL "),
                     law_sizes={n:sum(line.split()[1]==n for line in law_cells) for n in sorted({line.split()[1] for line in law_cells},key=int)},
                     cell_probes=lines('reference.cc_cells'),matched_counted_lines=len(counted),matched_table_lines=len(table),negative_control=lines('control'),dependents=len(consumers),consumer_manifests=consumers,
                     status="blocked: no dependent, partial Rust bodies and macOS-only cases"))
Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
if failed: sys.exit("Opt-in Rust tests failed. See evidence.json for both outcomes.")
