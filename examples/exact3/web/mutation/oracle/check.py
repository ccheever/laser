"""Stage shared declarations and test only this group's production K."""
import vectors, suites
import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
commands = report['commands'] = []

def run(*args, reject=False):
    label = shlex.join(list(map(str,args)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(key):
            label = label.replace(env[key],'$'+key)
    print(label,flush=True)
    commands.append(label)
    proc = subprocess.run(args,capture_output=True,text=True)
    if (proc.returncode!=0)!=reject:
        raise RuntimeError(proc.stdout[-2200:]+proc.stderr[-2200:])
    return proc.stdout

def item(file,name):
    src = (Path(env['RUST_TREE'])/'web/src'/(file+'.rs')).read_text()
    start = src.rindex('\n',0,src.index('fn '+name+'('))+1
    return src[start:src.index('\n}',start)+2]+'\n'

def harvest():
    stock = ''.join(item('mutation_gates',name) for name in ['resource_gate','keyed_gate'])
    (work/'stock.rs').write_text(stock)
    shutil.copy('oracle/harvest.rs',work)
    run('rustc','--edition=2021','-O',work/'harvest.rs','-o',work/'harvest')
    rows = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest': path.write_text(rows)
    assert rows==path.read_text()
    report['oracle_rows']=len(rows.splitlines())

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in (34,92) else '\\x%02x'%b for b in s.encode())+'"'

def tests():
    result = []
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        k,n,g,m,s,w = line.split('\t')
        call = f'web_mutation_gate(keyed: {k}, count: {n}, gate: {lit(g)}, mounted: {lit(m)}, stand: {lit(s)}, edit dst: buf.as_mut_slice()'
        size = len(w.encode())
        result.append(f'''pub fn test_web_mutation_gate_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8, {size}]=fixed_new()
\tif {call}.take_mut({size-1}))!=-1: return false
\tif {call})!={size}: return false
\treturn buf.as_slice().eq_at(0, {lit(w)})
''')
    return '\n'.join(result)+Path('oracle/boundaries.lsrk').read_text()

def stage():
    shutil.copy('../types.lsrk',work)
    latest = max(Path('../../base/snapshot').glob('[0-9]*'))
    for p in Path('vendor/base').glob('*/*.lsrk'):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,'matches snapshot',latest.name)
        shutil.copy(p,work)
    path = work/'webmutation.lsrk'
    files=[Path(f) for f in Path('order').read_text().splitlines()]
    for f in files:
        if f.parts[:2]==('vendor','plan'): assert f.read_bytes()==(Path('../..')/f.relative_to('vendor')).read_bytes()
    unit=re.sub(r'(?m)^from .* import .*\n','','\n'.join(p.read_text() for p in files))
    sanitize=Path('../sanitize/sanitize.lsrk').read_text()
    path.write_text(unit+'\n'+sanitize[sanitize.index('fn web_sanitize_append'):sanitize.index('@export_abi\npub fn web_escape_inline_style')])
    return path

def replay(source,extra=""):
    path = work/'replay.lsrk'
    cases = tests()+"\n"+extra
    path.write_text(source+'\n'+cases)
    data=json.loads(run(laser,'test',path,'--json','--pilot-fuel','200000000'))
    print(data,flush=True)
    assert data['ok'] and data['passed']==cases.count('pub fn test_')
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    report['replay']=data

def main():
    path=stage()
    if mode=='matrix':
        import matrix
        rows=matrix.prepare(work,item,run)
        print('generated boundary cases',len(rows),flush=True)
        Path('oracle/matrix.json.gz').write_bytes(vectors.gzip.compress(json.dumps(rows).encode(),mtime=0))
        (work/'matrix.json').write_text(json.dumps(matrix.compare(work,run)))
        return
    if mode=='mutate':
        import mutants
        print(mutants.audit(path.read_text(),tests()+'\n'+vectors.tests(vectors.load()+vectors.matrix_rows(),lit),int(sys.argv[2]) if len(sys.argv)>2 else 5))
        return
    if mode in ('capture','fixtures','replay','integration','full'):
        if mode=='capture':
            results=suites.suites(work,True,run)
            assert all(not r['exit'] and r['passed'] for r in results.values())
        if mode in ('capture','fixtures'):
            print(vectors.harvest(work,True),flush=True)
        if mode in ('integration','full'):
            data=suites.suites(work,False,run,mode=='full')
            assert all(not r['exit'] and r['passed'] for r in data.values())
        else:
            replay(path.read_text(),vectors.tests(vectors.load()+vectors.matrix_rows(),lit))
        return
    if mode not in ('k','test'):
        report['rustc']=run('rustc','--version').strip()
        harvest()
    if mode!='bench': replay(path.read_text())
    if mode=='test': return
    for target in ['native64','wasm32']:
        args=['--emit-abi',work,'--static-lib',work/'libwebmutation.a'] if target=='native64' else ['--target=wasm32','-o',work/'webmutation.wasm']
        log=run(laser,'build',path,'--release','--lean',*args)
        a,t=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)',log,re.M).groups())
        report[target]=dict(approved=a,residual=t-a)
    if mode=='k': return
    if mode=='bench':
        import resource
        shutil.copy('oracle/compare.rs',work)
        env['BINDINGS']=str(work/'webmutation.rs')
        run('rustc','--edition=2021','-O',work/'compare.rs','-L',work,'-lstatic=webmutation','-o',work/'compare')
        pairs = run(work/'compare')
        print('rust_ns k_ns control_ns rust_capacity k_capacity',flush=True)
        print(pairs)
        report['pairs']=[list(map(int,row.split())) for row in pairs.splitlines()]
        report['children_maxrss']=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        Path('baseline.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    faults=[]
    for good,bad in [('count!=2','count==2'),('p0=>','p1=>')]:
        mutated=work/'seed.lsrk'
        mutated.write_text(path.read_text().replace(good,bad)+'\n'+tests())
        data=json.loads(run(laser,'test',mutated,'--json',reject=True))
        assert not data['ok'] and data['failed']>0
        faults.append([good,bad])
    report['refused']=faults
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
main()
