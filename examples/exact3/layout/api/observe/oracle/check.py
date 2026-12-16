from work import *
from saved import link_saved
from saved_faults import verify as saved_faults
from stock import stock
from bypass import bypass
from live import live
from reviewer import reviewer
from overflow import overflow
from exercised import exercised
from faults import faults
from vectors import save_vectors,replay_rows
from collect import install
from state import state_files,state_replay
import sys,platform,hashlib
from adapter.integrate import integrated,bindings
os.chdir(ROOT)
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
def provenance():
    import csv
    with open('coverage.csv') as f:
        files=[RUST/row['rust_path'] for row in csv.DictReader(f)]
    hashes={'exact3':hashlib.sha256(b''.join(f.read_bytes() for f in files)).hexdigest(),
            'compiler':hashlib.sha256(Path(shutil.which(LASER)).read_bytes()).hexdigest()}
    compiler=os.getenv('K_PIN') or os.environ['LASER_PIN']
    if os.getenv('LASER_PIN'): assert compiler==os.environ['LASER_PIN']
    reference=os.environ['EXACT3_PIN']
    for commit in (compiler,reference): assert re.fullmatch('[0-9a-f]{40}',commit)
    return dict(exact3_pin=reference,compiler_pin=compiler,
                exact3_sha256=hashes['exact3'],compiler_sha256=hashes['compiler'])
def vector(name,actual):
    file=Path('oracle')/name
    assert file.read_text()==actual,name

def harvest():
    w=workspace('harvest')
    src=w/'layout/api/src/incremental'
    file=src/'unfinished.rs'
    shutil.copyfile(file,OUT/'unfinished.rs')
    shutil.copyfile('oracle/entry.rs',OUT/'entry.rs'); run('rustc','--edition=2021','-O','entry.rs','-o','entry')
    expected=run(OUT/'entry')
    vector('entry.txt',expected)
    trace=OUT/'entry.tsv'
    trace.write_text('')
    file.write_text(replace_fn(file.read_text(),'unfinished',lambda b:Path('oracle/flags.rs').read_text()+Path('oracle/trace.rs').read_text().replace('BODY',b)))
    log=install(src)
    counts=suite(w,'exact-layout',{'OBS_TRACE':str(trace),'OBS_ROWS':str(log)})
    counts['state_vectors']=state_files(log)
    data=save_vectors(log.read_text())
    vector('rows.txt',data)
    counts['transition_vectors']=len(data.splitlines())
    recorded=[r.split() for r in data.splitlines() if r.startswith('1 ')]
    assert all(len(r)==180+int(r[179]) and int(r[179])<=16 for r in recorded)
    counts['effect_sequences']=len(recorded)
    counts['arena_actions']=sum(int(r[179]) for r in recorded)
    rows=trace.read_text().splitlines()
    assert rows and all(x.split('\t')[1] in expected.splitlines() for x in rows)
    counts.update(distinct_entries=len(set(x.split('\t')[1] for x in rows)),fixtures=len(set(x.split('\t')[0] for x in rows)))
    return counts

def source():
    return link_saved('\n'.join([(API/'shared.lsrk').read_text(),*(Path(p).read_text() for p in Path('SOURCES').read_text().split())]))
def replay():
    raw=''.join('\\x%02x'%int(x) for x in Path('oracle/entry.txt').read_text().split())
    return f"""pub fn test_la_observe_entries() -> bool:
\tfacets fuel
\tlet cases=b"{raw}"
\tfor i in 0..<192:
\t\tlet flags=as_u32(cases[i*2])
\t\tlet reason=as_u32(cases[i*2+1])
\t\tif la_layout_job_unfinished(flags)!=reason: return false
\t\tif la_in_turn(flags)!=(reason==5): return false
\t\tif la_finished(flags:, allowed: 0)!=(reason==0): return false
\t\tfor allow in 1..<8:
\t\t\tif la_finished(flags:, allowed: as_u32(1)<<allow)!=(reason==0 or reason==allow): return false
\t\tlet bit=as_u32(1)<<reason
\t\tif not la_finished(flags:, allowed: bit): return false
\t\tif reason!=0 and la_finished(flags:, allowed: 255-bit): return false
\treturn true
"""
def bench():
    shutil.copyfile(RUST/'layout/api/src/incremental/unfinished.rs',OUT/'unfinished.rs')
    (OUT/'bench.rs').write_text(Path('oracle/entry.rs').read_text().split('fn main()')[0]+Path('oracle/bench.rs').read_text())
    run('rustc','--edition=2024','-O',*bindings(),'bench.rs','-o','bench')
    print('pair,rust_ns,k_ns,checksum,rust_input_bytes,k_input_bytes')
    print(run(OUT/'bench'),end='')
def build(src):
    path=OUT/'observe.lsrk'
    path.write_text(src)
    results={}
    for target,args in [('native64',['--emit-abi',OUT,'--static-lib',OUT/'libobserve.a']),('wasm32',['-o',OUT/'observe.wasm'])]:
        flags=['--target='+target,'--lean','--json']
        d=json.loads(run(LASER,'verify',path,*flags))
        assert d['ok'] and d['lean_certify_ok']
        a,n=d['lean_approved_sites'],d['lean_total_sites']
        assert json.loads(run(LASER,'build',path,*flags,'--release',*args))['ok']
        results[target]=dict(approved=a,total=n,residual=n-a)
    print(results,flush=True)
    return results
def tests(src):
    path=OUT/'replay.lsrk'
    path.write_text(src+'\n'+replay()+Path('oracle/children.lsrk').read_text()+Path('oracle/slots.lsrk').read_text()+(API/'oracle/storage/bookmark_tests.lsrk').read_text()+Path('oracle/compare.lsrk').read_text()+replay_rows()+Path('oracle/lifetimes.lsrk').read_text()+state_replay())
    d=completed_test(path)
    print({k:v for k,v in d.items() if k!='entries'},flush=True)
    return d
if __name__=='__main__':
    src=source()
    if mode=='replay': tests(src); sys.exit()
    if mode=='build': build(src); sys.exit()
    if mode=='bench': build(src); bench(); sys.exit()
    pins=provenance()
    toolchain=(RUST/'rust-toolchain.toml').read_text()
    version=re.search(r'channel\s*=\s*"([^"]+)"',toolchain)[1]
    assert run('rustc','--version').split()[1]==version,version
    e=dict(**pins,rustc=run('rustc','--version').strip(),host=platform.platform(),source_sha256=hashlib.sha256(src.encode()).hexdigest())
    e['shared_sha256']={name:hashlib.sha256((API/name).read_bytes()).hexdigest() for name in
        ('shared/pages.lsrk','shared/bookmarks.lsrk','oracle/storage/bookmarks.lsrk')}
    e['rung1']=dict(commands=['laser verify observe.lsrk --target={native64,wasm32} --lean --json','laser build observe.lsrk --target={native64,wasm32} --release --lean --json'],targets=build(src))
    e['rung2']=dict(stock=stock(),harvest=harvest(),entry_vectors=len(Path('oracle/entry.txt').read_text().splitlines()),command='laser test replay.lsrk --json',tests=tests(src))
    replay_src=(OUT/'replay.lsrk').read_text()
    names=re.findall(r'^pub fn (test_la_\w+)\(',replay_src,re.M)
    driver='\n@export_abi\npub fn la_obs_replay(id: u32) -> bool:\n\tfacets fuel\n'
    for i,name in enumerate(names): driver+=f'\tif id=={i}: return {name}()\n'
    (OUT/'wasm.lsrk').write_text(replay_src+driver+'\treturn false\n')
    run(LASER,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm')
    print(run('node',ROOT/'oracle/wasm.mjs','replay.wasm',str(len(names))))
    assert len(names)==e['rung2']['tests']['passed']
    e['rung2']['exercised']=exercised(len(names))
    e['rung2'].update(wasm_passed=len(names),wasm_command='laser build wasm.lsrk --target=wasm32 --release --lean -o replay.wasm && node oracle/wasm.mjs replay.wasm '+str(len(names)),
                      mutation_command='laser test fault.lsrk --json',mutants_refused=faults(replay_src))
    e['producers']=dict(command='python3 oracle/join.py',tests=json.loads(run('python3',ROOT/'oracle/join.py')))
    e['rung2']['mutations_refused']=len(e['rung2']['mutants_refused'])
    e['rung2']['compatibility_only']=['set insertion','overlapping retained ranges']
    assert set(e['rung2']['compatibility_only'])<=set(e['rung2']['mutants_refused'])
    print('Base table snapshot',e['producers']['tests']['base_table_snapshot'],flush=True)
    rejected=bypass()
    e['rung3']=dict(bypasses_rejected=rejected,expected_answer_bypasses_rejected=len(rejected),suites=integrated(),
                    cold_faults=dict(command='python3 oracle/saved_faults.py',results=saved_faults()))
    cold=Path('layout/api/src/job/cold.rs')
    assert (RUST/cold).read_bytes()==(OUT/'integrated'/cold).read_bytes()
    e['rung3'].update(cold_sha256=hashlib.sha256((RUST/cold).read_bytes()).hexdigest(),
                      adapter_calls=live(),overflow_modes=overflow(),reviewer_faults=reviewer())
    assert provenance()==pins
    for stock_suite,adapter in zip(e['rung2']['stock']['suites'],e['rung3']['suites']):
        assert stock_suite==adapter
    output=OUT/'evidence.json'
    output.write_text(json.dumps(e,indent=2)+'\n')
    print('Evidence written to',output)
    # The lead removes the snapshot before running its disposable group copy.
    # Only create a missing report under the lead's build directory.
    report=ROOT/'evidence.json'
    if ROOT.is_relative_to(OUT.parent/'layout-api') and not report.exists():
        with report.open('x') as f: f.write(output.read_text())
