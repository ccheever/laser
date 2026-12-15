from work import *
from faults import faults
from vectors import save_vectors,replay_rows
from collect import install
from state import state_files,state_replay
import sys,platform,hashlib
from adapter.integrate import integrated,bindings
os.chdir(ROOT)
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
def pin(name):
    return (Path(os.environ['KPORT'])/(name+'-pin')).read_text().strip()
def vector(name,actual):
    file=Path('oracle')/name
    if mode=='capture' and not file.exists(): file.write_text(actual)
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
    state_files(log,mode=='capture')
    counts['state_vectors']=3
    data=save_vectors(log.read_text())
    vector('rows.txt',data)
    counts['transition_vectors']=len(data.splitlines())
    rows=trace.read_text().splitlines()
    assert rows and all(x.split('\t')[1] in expected.splitlines() for x in rows)
    counts.update(distinct_entries=len(set(x.split('\t')[1] for x in rows)),fixtures=len(set(x.split('\t')[0] for x in rows)))
    return counts

def source():
    return '\n'.join([ (API/'shared.lsrk').read_text(),*(Path(p).read_text() for p in Path('SOURCES').read_text().split())])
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
\t\tlet bit=as_u32(1)<<reason
\t\tif not la_finished(flags:, allowed: bit): return false
\t\tif reason!=0 and la_finished(flags:, allowed: 255-bit): return false
\treturn true
"""
def bench():
    shutil.copyfile(RUST/'layout/api/src/incremental/unfinished.rs',OUT/'unfinished.rs')
    (OUT/'bench.rs').write_text(Path('oracle/entry.rs').read_text().split('fn main()')[0]+Path('oracle/bench.rs').read_text())
    run('rustc','--edition=2024','-O',*bindings().split(),'bench.rs','-o','bench')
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
    path.write_text(src+'\n'+replay()+Path('oracle/children.lsrk').read_text()+Path('oracle/compare.lsrk').read_text()+replay_rows()+Path('oracle/lifetimes.lsrk').read_text()+state_replay())
    d=json.loads(run(LASER,'test',path,'--json'))
    assert d['ok'] and len(d['arms'])==3 and d['passed']>0
    print(d,flush=True)
    return d
if __name__=='__main__':
    src=source()
    if mode=='replay': tests(src); sys.exit()
    if mode=='build': build(src); sys.exit()
    if mode=='bench': build(src); bench(); sys.exit()
    e=dict(exact3_pin=pin('exact3'),compiler_pin=pin('compiler'),rustc=run('rustc','--version').strip(),host=platform.platform(),source_sha256=hashlib.sha256(src.encode()).hexdigest())
    e['rung1']=dict(commands=['laser verify observe.lsrk --target={native64,wasm32} --lean --json','laser build observe.lsrk --target={native64,wasm32} --release --lean --json'],targets=build(src))
    e['rung2']=dict(harvest=harvest(),entry_vectors=192,command='laser test replay.lsrk --json',tests=tests(src))
    replay_src=(OUT/'replay.lsrk').read_text()
    names=re.findall(r'^pub fn (test_la_\w+)\(',replay_src,re.M)
    driver='\n@export_abi\npub fn la_obs_replay(id: u32) -> bool:\n\tfacets fuel\n'
    for i,name in enumerate(names): driver+=f'\tif id=={i}: return {name}()\n'
    (OUT/'wasm.lsrk').write_text(replay_src+driver+'\treturn false\n')
    run(LASER,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    print(run('node',ROOT/'oracle/wasm.mjs','replay.wasm',str(len(names))))
    e['rung2'].update(wasm_passed=len(names),mutants_refused=faults(replay_src))
    e['rung3']=integrated()
    assert pin('compiler')==e['compiler_pin']
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
