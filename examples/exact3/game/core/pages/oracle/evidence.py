from collections import Counter
import csv
import json
import os
from pathlib import Path
import platform
import re
import sys
import hashlib

group = Path(sys.argv[1])
def pin(name):
    keys = ("K_PIN", "LASER_PIN", "COMPILER_PIN") if name == "compiler" else ("EXACT3_PIN",)
    for key in keys:
        if os.environ.get(key):
            return os.environ[key]
    return (Path(os.environ["KPORT"]) / (name+"-pin")).read_text().strip()

def lean(target):
    x = json.loads(Path(target+'.json').read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"]=="lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"]-approved)

a,b = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',Path("tests.log").read_text()).groups()
assert int(a)==int(b)==len(re.findall(r"^pub fn test_gc_pages_",Path("tests.lsrk").read_text(),re.M))>=79
compiler=Path("compiler.log").read_text().strip()
assert compiler==pin("compiler") and re.fullmatch("[a-f0-9]{40}",compiler)
rustc=Path("rustc.log").read_text().strip()
assert rustc.startswith("rustc 1.100.1 ")
receipt = dict(host=platform.platform(), compiler=compiler, rustc=rustc,
               exact3=pin("exact3"), audit=Path("audit.log").read_text().splitlines(),
               binary=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
               source=hashlib.sha256(Path("pages.lsrk").read_bytes()).hexdigest(),
               rung1=dict(native64=lean("native64"), wasm32=lean("wasm32")),
               rung2=dict(commands=["cargo build --offline --locked -p exact-game-core",
                                    "./record", "laser test tests.lsrk --json --native-timeout-ms 3600000", "python3 oracle/mutate.py"],
                          tests=int(a), test_sha256=hashlib.sha256(Path("tests.lsrk").read_bytes()).hexdigest(),
                          declarations=Path("registration.txt").read_text().splitlines(),
                          mutations=Path("mutations.log").read_text().splitlines(), index_steps=int(Path("wasm.log").read_text().split()[0])))
from adapter.shared import append
receipt['rung1']['commands']=['python3 oracle/adapter/shared.py','laser verify TARGET/pages.lsrk --lean --target=TARGET --json','laser build TARGET/pages.lsrk --release --lean --target=TARGET','python3 oracle/adapter/arena.py','cc -std=c11 -O2 -c abi/bridge.c -o bridge.o','ar rcs libpages.a bridge.o']
for target in ('native64','wasm32'):
    full=Path(target,'pages.lsrk').read_text()
    assert full==Path('pages.lsrk').read_text()+append(target=='native64')
    receipt['rung1'][target]['source']=hashlib.sha256(full.encode()).hexdigest()
receipt['rung2']['commands'].append('python3 oracle/adapter/seams.py')
shared=json.loads(Path('seams.test.json').read_text())
checked=[t['name'] for t in shared['entries'][0]['tests']]
assert shared['ok'] and len(checked)>=10 and checked==re.findall(r'^wasm32 (test_\w+)$',Path('seams.log').read_text(),re.M)
receipt['rung2']['shared']=dict(tests=checked,arms=shared['arms']+['wasm32'],sha256=hashlib.sha256(Path('seams.lsrk').read_bytes()).hexdigest())
observations=json.loads(Path('shared-vectors.json').read_text())
assert set(observations)=={'pagehash','blockbind','ordkeys','tickets'}
assert sum(item['observations'] for item in observations.values())>=2316
for item in observations.values():
    assert item['native_refused']==['skip','replace'] and item['targets']==['native64','wasm32']
    for name,digest in item['inputs'].items():
        provider='shared' if name.endswith('.lsrk') else 'oracle/base'
        assert hashlib.sha256((group.parent/provider/name).read_bytes()).hexdigest()==digest
receipt['rung2']['shared']['vectors']=observations
receipt['rung2']['commands'].append('python3 oracle/shared_vectors.py')
assert receipt["binary"]==Path("compiler.sha256").read_text().strip()
assert re.fullmatch("[a-f0-9]{40}",receipt["exact3"])
receipt["release_lto"]=os.environ["CARGO_PROFILE_RELEASE_LTO"]
def results(name):
    s=Path(name+".log").read_text()
    groups=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",s)
    assert groups, name
    totals = dict(zip(("passed","failed","ignored"), (sum(map(int, col)) for col in zip(*groups))))
    if totals["failed"]:
        totals["failures"] = re.findall(r"^test (\S+) .*FAILED$",s,re.M)
        totals["assertions"] = re.findall(r"panicked at ([^\n]+\nassertion [^\n]+\n +left: [^\n]+\n +right: [^\n]+)",s)
        totals["errors"] = re.findall(r"^error: .+$",s,re.M)
    return totals

core=Path("debug-exact-game-core.log").read_text()
names=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",Path("cases.log").read_text(),re.M)
linked=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",core,re.M)
assert len(names)==54 and set(names)<=set(linked)
reg=re.findall(r"^test paged::registration_tests::(\w+) \.\.\. ok$",core,re.M)
assert len(reg)==2
trace=Path('order.bin').read_bytes()
assert trace.count(255)==101 and len(trace)==101+2*685
from join_sources import source,prelude
assert Path('pages.lsrk').read_text()==source(group)
assert Path('projection.lsrk').read_text()==source(group,store=True)
assert Path('fixture_store.lsrk').read_text().startswith(source(group,store=True))
receipt['prelude_sha256']=hashlib.sha256(prelude(group).encode()).hexdigest()
receipt['projection_sha256']=hashlib.sha256(Path('projection.lsrk').read_bytes()).hexdigest()
receipt['rung2']['parity']={}
for name in ('tests','fixture_store'):
    report=json.loads(Path(name+'.test.json').read_text())
    item,=report['entries']
    assert report['ok'] and item['status']=='complete' and item['path']==name+'.lsrk'
    receipt['rung2']['parity'][name]=dict(version=report['test_report_version'],arms=report['arms'],passed=report['passed'])
seeds=receipt['rung2']['mutations']
assert len(set(seeds))==len(seeds)>=76
assert {'refused loan_epoch','refused loan_extent','refused loan_copy'}<=set(seeds)
assert {'refused root_serial','refused empty_decode','refused short_header','refused short_word'}<=set(seeds)
assert {'refused '+name for name in ('stream_cmp','ticket_store','ticket_column','ticket_cmp','ticket_link','address','cell_type','cell_bound','root_leaf','exhausted','dead_hint','guard_alias','probe_init','guard_open','changed_address','retire_ticket','reuse')}<=set(seeds)
assert {'refused '+n for n in ['new_serial','clone_poison','rollover','capacity_limit','owned_poison']}<=set(seeds)
assert all(m.startswith('refused ') for m in receipt['rung2']['mutations'])
receipt['rung2'].update(comparisons=(len(trace)-101)//2,map_traces=Path("vectors.lsrk").read_text().count("pub fn test_gc_pages_map_"),wasm=Path('wasm.log').read_text().strip(),
                         oracle_cases=results('cases'),inputs=Path('inputs.txt').read_text().splitlines())
receipt['rung2']['commands']+=['./index','./order','./maps','./cases --test-threads=2','node oracle/wasm.mjs','node oracle/block_wasm.mjs']
fixture=Path('fixture.log').read_text()
assert '10/10 passed' in fixture and fixture.count('refused')==2
assert Path('store.txt').read_bytes()==(group/'oracle/store.txt').read_bytes()
fx=re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',fixture)
assert fx and fx[1]==fx[2]
receipt['rung2'].update(store_projection=dict(tests=int(fx[1]),mutations=re.findall(r'^refused (\w+)',fixture,re.M),lean=lean('fixture')),
                         exports=Path('symbols.log').read_text().strip())
receipt['rung2']['commands']+=['./store','python3 oracle/store.py','laser test fixture_store.lsrk --json --native-timeout-ms 3600000','laser verify fixture_store.lsrk --lean --json']
receipt['rung2']['commands']+=['./numeric','./block_test']
receipt['rung2']['commands']+=['cargo build --release --offline --locked -p exact-game-core --message-format=json',
    './decode','laser build projection.lsrk --release --lean --target=native64 --symbol-prefix gc_projection_ --emit-abi projection --static-lib libprojection.a','python3 oracle/symbols.py']
layouts={}
for line in Path('decode.log').read_text().splitlines():
    fields=line.split()
    layout,seed=fields[1],fields[3]
    counts=dict(zip(fields[4::2],map(int,fields[5::2])))
    assert set(counts)=={'accepted','end','count','order'} and min(counts.values())>0 and sum(counts.values())>=1000000
    assert layout not in layouts
    layouts[layout]=dict(seed=seed,**counts)
assert set(layouts)==set('012345')
receipt['rung2']['decode']=layouts
receipt['rung2']['typed_rows']=Path('blocks.log').read_text().strip()
assert receipt['rung2']['typed_rows']=='36876 typed row edits matched across both page widths'
numeric, hinted=Path('numeric.log').read_text().splitlines()
receipt['rung2']['native_numeric']=numeric
receipt['rung2']['hinted']=hinted
assert hinted=='3072 hinted batches 39936 edits 396288 probes matched'
assert receipt['rung2']['native_numeric']=='34815 numeric operations and signed boundary round trip matched'
assert receipt['rung2']['wasm']=='672 wasm32 edits matched'
receipt['rung2']['wasm_rows']=Path('block-wasm.log').read_text().strip()
assert receipt['rung2']['wasm_rows']=='18438 wasm32 row edits matched'
receipt['rung2']['wasm_cells']=Path('cell-wasm.log').read_text().strip()
assert receipt['rung2']['wasm_cells']=='146 wasm32 cell edits and refusals matched'
receipt['rung2']['commands']+=['node oracle/cell_wasm.mjs','./graph_test','node oracle/graph_wasm.mjs']
receipt['rung1']['commands']+=['laser verify cell_graph.lsrk --lean --target=TARGET --json','laser build cell_graph.lsrk --target=TARGET --release --lean']
receipt['rung1']['cell_graph']={}
for target,log in [('native64','graph-build.log'),('wasm32','graph-wasm-build.log')]:
    root=lean('graph-'+target)
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',Path(log).read_text()).groups())
    receipt['rung1']['cell_graph'][target]=dict(approved=approved,residual=total-approved,entry=root)
receipt['rung2']['cell_graph']=Path('graph-native.log').read_text().strip()
assert receipt['rung2']['cell_graph']==Path('graph-wasm.log').read_text().strip()=='shared cell copy, edit and refusals matched'
packages=['exact-game-core','exact-game-physics-kinematic']
commands=['python3 oracle/adapter/trace.py WORK','rustc --edition 2021 -Lnative=WORK -lstatic=pages oracle/adapter/constants.rs -o WORK/constants',
          './constants > page_constants.rs','python3 oracle/adapter/overlay.py WORK']
commands+=['PAGES_TRACE=once cargo test --offline --locked -p exact-game-core --lib --test suite paged -- --show-output']
profiles={}
baseline={}
challenges=['sorted','hint','read','put','take','memo','key','commit','resume','label']
for op in challenges:
    log=Path('challenge-'+op+'.log').read_text()
    assert 'PAGES_CHANGED '+op+' ' in log and '0 passed; 1 failed;' in log
    case={'label':'paged_comparison::a_key_is_compared_as_it_is_stored','memo':'paged::paged_resources_save_hash_restore_diff_and_do_not_warn','take':'paged_bulk::due_prefix_matches_the_ordered_entries_and_keeps_the_snapshot'}.get(op,'paged_range::streaming_updates_revalidate_relocated_and_reused_rows')
    commands.append('PAGES_TRACE=challenge PAGES_ACTIVE='+op+' cargo test --offline --locked -p exact-game-core --test suite '+case+' -- --exact')
for profile in ['debug','release']:
    profiles[profile]={}
    baseline[profile]={}
    for package in packages:
        commands.append('cargo test --offline --locked -p '+package+' --no-fail-fast'+(' --release' if profile=='release' else ''))
        commands.append('stock '+commands[-1])
        baseline[profile][package]=results('stock-'+profile+'-'+package)
        profiles[profile][package]=results(profile+'-'+package)
commands+=['cargo build --offline --locked -p exact-game-core --release --message-format=json',
           'PAGES_TRACE=all ./stock-dispatch','./stock-retained','PAGES_TRACE=all ./linked-dispatch','./linked-retained',
           'cmp stock.answers linked.answers','python3 oracle/adapter/compare.py']
dispatch=json.loads(Path('dispatch.json').read_text())
assert dispatch['operations'] and dispatch['original_test_returns']
rules=(group/'oracle/adapter/dispatch.txt').read_text().splitlines()
assert dispatch['return_omissions_refused']==sum(len(line.split())-1 for line in rules)
assert set(dispatch['operations'])==set(dispatch['stock_substitutions_refused'])
# Keep the full chronological trace in scratch. Avoid committing tens of
# thousands of repeated return names for the generated scalar workload.
scalar=dispatch['operations']['scalar']
dispatch['scalar_returns']=dict(sorted(Counter(scalar).items()))
dispatch['operations']['scalar']=list(dict.fromkeys(scalar))
dispatch['trace_sha256']=hashlib.sha256(Path('linked.calls').read_bytes()).hexdigest()
answers=Path('linked.answers').read_bytes()
assert answers and answers==Path('stock.answers').read_bytes()
borrowed=Path('linked.borrowed').read_text()
assert borrowed==Path('stock.borrowed').read_text() and len(borrowed.splitlines())==4
dispatch['retained_references']=borrowed.splitlines()
commands+=['./stock-borrowed','./linked-borrowed','cmp stock.borrowed linked.borrowed']
dispatch['answers_sha256']=hashlib.sha256(answers).hexdigest()
causal=json.loads(Path('causal.json').read_text())
assert set(causal)==set(dispatch['operations'])
assert all(row['ignored_stock_refused'] and row['effect'] in ('panic','different') for row in causal.values())
commands+=['python3 oracle/adapter/profiles.py','python3 oracle/adapter/causal.py']
comparison=json.loads(Path('profiles.json').read_text())
matched=all(p['matched'] for p in comparison.values())
assert matched==(not Path('integration.failed').exists())
receipt['rung3']=dict(commands=commands,profiles=profiles,dispatch=dispatch,probe=results('probe'),
                      stock_profiles=baseline,comparison=comparison,matched_stock=matched,
                      challenge=causal,original_stream_challenges=['sorted','hint'],original_challenges=challenges,
                      challenged_entries=len(causal),ignored_returns_refused=sum(x['ignored_stock_refused'] for x in causal.values()),
                      full_check_passed=matched and not any(r['failed'] for by_pkg in profiles.values() for r in by_pkg.values()),
                      paged_tests=sorted(linked),
                      scope="K owns the directory and retained row trees, edit and stream decisions, shape, validation and comparison. Shared K owns bound rows, ticket and free-link storage, operand order, numeric and registered Labelled comparisons and four registered page hashes. Rust supplies open payloads, stable views, Data conversions, game callbacks and unsupported diagnostics.")
assert len(set(linked))==56
release=Path('release-exact-game-core.log').read_text()
optimized=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",release,re.M)
assert len(set(optimized))==24 and set(optimized)<=set(linked)
receipt['rung3']['release_paged_tests']=sorted(optimized)
with (group / 'coverage.csv').open() as stream:
    ledger=list(csv.DictReader(stream))
assert len(ledger)==len({r['rust_path'] for r in ledger})==13
assert sum(int(r['rust_lines']) for r in ledger)==3101
paths={r['rust_path'] for r in ledger}
other_ledgers=[group.parent/'coverage.csv', *group.parent.glob('*/coverage.csv')]
for other in other_ledgers:
    if other.is_file() and other.resolve()!=group/'coverage.csv':
        with other.open() as stream:
            overlap=paths & {row['rust_path'] for row in csv.DictReader(stream)}
        assert not overlap,(other,overlap)
for row in ledger:
    rust=Path(os.environ['RUST_TREE'])/row['rust_path']
    assert len(rust.read_bytes().split(b'\n'))==int(row['rust_lines']),rust
    for source in row['k_paths'].split():
        assert (group/source).is_file()
receipt['rung3']['constants']=Path('page_constants.rs').read_text().splitlines()
receipt['coverage']={}
for rung in [0,1,2,3]:
    rows=[row for row in ledger if int(row['rung'])==rung]
    receipt['coverage'][str(rung)]={'files':len(rows),'lines':sum(int(row['rust_lines']) for row in rows)}
receipt['rung3']['adapter_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                                 for p in sorted((group/'oracle/adapter').iterdir()) if p.is_file()}
(group/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
