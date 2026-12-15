from pathlib import Path as P
import hashlib, json, os, platform, re, shutil, subprocess, sys

tmp=P(os.environ['TMPDIR'])
rust=P(os.environ.get('RUST_TREE','.'))
src=rust/'engine/core-engine/src'
laser=os.environ['LASER']
abi=tmp/'abi'
abi.mkdir(exist_ok=True)
def run(*args,cwd=None,refuse=False,expected='FAIL test_ce_'):
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if refuse and p.returncode and expected in p.stdout+p.stderr:
        return
    if p.returncode or refuse:
        print(p.stdout[-2200:],p.stderr[-2200:])
        raise RuntimeError(args)
    return p.stdout.strip('\n')

def pin(name):
    value = os.getenv('K_PIN',os.getenv('LASER_PIN')) if name=='compiler' else os.getenv('EXACT3_PIN')
    if value: return value
    f=P(os.environ.get('KPORT','.'))/(name+'-pin')
    return f.read_text().strip() if f.exists() else run('git','rev-parse','HEAD',cwd=rust if name=='exact3' else P(laser).resolve().parent)

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'

def original():
    text=''
    for file,name in [('native','encode_chrome_spec'),('tab_bar','encode_tab_spec')]:
        rs=(src/(file+'.rs')).read_text()
        start=rs.index('fn '+name+'(')
        text+=rs[start:rs.index('\n}',start)+2]+'\n'
    (tmp/'original.rs').write_text(text)

def spec():
    original()
    shutil.copy('oracle/spec.rs',tmp)
    run('rustc','--edition=2021','-O','spec.rs',cwd=tmp)
    data=run(tmp/'spec').replace(' \n','\n').rstrip()+'\n'
    path=P('oracle/spec.txt')
    assert path.read_text()==data

def replay_spec():
    tests=''
    for i,line in enumerate(P('oracle/spec.txt').read_text().splitlines()):
        a,b,c,answer=map(literal,line.split(' '))
        tests+=f"""
@export_abi
fn test_ce_spec_{i}() -> bool:
	var buf: FixedArray[u8,80]=fixed_new()
	let want={answer}
	let n=ce_native_spec(title:{a},symbol:{b},detail:{c},edit dst:buf.as_mut_slice().take_mut(want.len))
	if n!=want.len or not buf.as_slice().eq_at(0,{answer}): return false
	return ce_native_spec(title:{a},symbol:{b},detail:{c},edit dst:buf.as_mut_slice().take_mut(n-1))==4294967295
"""
    return tests+"""
@export_abi
fn test_ce_spec_invalid() -> bool:
	var buf: FixedArray[u8,4]=fixed_new()
	return ce_native_spec(title:b"\\xff",symbol:b"",detail:b"",edit dst:buf.as_mut_slice())==4294967294 and ce_native_spec(title:b"",symbol:b"",detail:b"",edit dst:buf.as_mut_slice().take_mut(0))==4294967295
"""

from join import join
from replay import tests

def build(name,files,tests,mutations):
    source=join(files)
    path=tmp/(name+'.lsrk')
    path.write_text(source)
    one=report['rungs'][1][name]={}
    for arch in ['native64','wasm32']:
        flags=['--target='+arch,'--lean']
        info=json.loads(run(laser,'verify',path,*flags,'--json'))
        assert info['lean_certify_ok'] and info['ok']
        n=info['lean_approved_sites']
        one[arch]=dict(approved=n,residual=info['lean_total_sites']-n)
        output=['--emit-abi',abi,'--static-lib',abi/('lib'+name+'.a')] if arch=='native64' else ['-o',tmp/(name+'.wasm')]
        run(laser,'build',path,*flags,'--release',*output)
    print(name,one,flush=True)
    test=tmp/(name+'_test.lsrk')
    test.write_text(source+tests)
    result=run(laser,'test',test)
    print(result,flush=True)
    passed,count=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert passed==count>0
    wasm=test.with_suffix('.wasm')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o',wasm)
    assert int(run('node','oracle/wasm.js',wasm))==count
    for label,(a,b) in mutations.items():
        assert source.count(a)==1,a
        test.write_text(source.replace(a,b)+tests)
        run(laser,'test',test,refuse=True)
    test.write_text(source+tests)
    report['rungs'][2][name]=dict(tests=count,wasm=count,refused=list(mutations))


def verify_reference():
    from overlay import harvest
    out = {}
    for label, data in zip(['nav', 'tabs', 'dialogs','side'], (*harvest(),(tmp/'sidetrace').read_text())):
        path = P('oracle')/(label+'.jsonl')
        assert path.read_text() == data, label
        lines = data.splitlines()
        out[label] = dict(calls=len(lines), unique=len(set(lines)),
                          sha256=hashlib.sha256(data.encode()).hexdigest())
    out['cases'] = re.findall(r'^test (.+) \.\.\. ok$', (tmp/'harvest.log').read_text(), re.M)
    return out

def faults():
    import csv
    names = [x for x in P('modules').read_text().split() if '/' not in x]
    # Two workers, each with a private copy. Cargo retains its two jobs.
    from concurrent.futures import ThreadPoolExecutor
    def attempt(name):
        report=tmp/(name+'.tsv')
        report.unlink(missing_ok=True)
        p=subprocess.run(['bash','oracle/mutations.sh',name])
        with report.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==5 and all(row['file']==name+'.lsrk' for row in rows)
        assert not p.returncode or any(r['result']=='SURVIVED' for r in rows)
        return rows
    with open('mutation-survivors.tsv') as f:
        reasons={(x['file'],x['line'],x['was'],x['became']):x['reason']
                 for x in csv.DictReader(f,delimiter='\t')}
    table=[]
    names.sort(key=lambda name:name not in ('packet','navigation','payload'))
    with ThreadPoolExecutor(max_workers=2) as workers:
        for rows in workers.map(attempt,names):
            for row in rows:
                if row['result']=='SURVIVED':
                    key=tuple(row[x] for x in ('file','line','was','became'))
                    row['equivalent']=reasons.pop(key)
                    assert row['equivalent']
                else:
                    assert row['result']=='refused'
                del row['seconds']
                table.append(row)
    assert not reasons
    return table

def main():
    global report
    stage=sys.argv[1] if len(sys.argv)>1 else 'all'
    assert stage in ('all','bench','k','join','oracle','integrated','mutations','generated')
    report=dict(host=platform.platform(),rustc=run('rustc','--version'),compiler=pin('compiler'),exact3=pin('exact3'),
                compiler_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),
                rungs={1:dict(commands=['laser verify NAME.lsrk --target=ARCH --lean --json','laser build NAME.lsrk --target=ARCH --lean --release (native64 static ABI and wasm32)']),
                       2:dict(commands=['rustc -O spec.rs && ./spec','laser test NAME_test.lsrk (original and mutations)','laser build NAME_test.lsrk --target=wasm32 --lean --release','node oracle/wasm.js NAME_test.wasm',
                       'cargo test --offline --locked -p exact-core-engine --lib -- native:: ce_tab_inputs','bash oracle/mutations.sh FILES (--seed 1 --max 5 per file)'])})
    from audit import inventory,semantic
    if stage in ('all','oracle','bench'):
        spec()
    if stage in ('all','oracle'):
        report['rungs'][2]['inventory']=inventory(run,tmp)
    if stage in ('all','bench','k'):
        build('specs',['vendor/base/text','vendor/base/radix','../types','spec'],replay_spec(),{'delimiter':('dst[at]=58','dst[at]=59'),'short':('s.len>=dst.len-at','s.len>dst.len-at')})
        if stage=='bench':
            shutil.copy('oracle/bench.rs',tmp)
            run('rustc','-O','--edition=2021','bench.rs','-L','abi','-lstatic=specs',cwd=tmp)
            print(run(tmp/'bench'))
            return
        build('ce_native',P('modules').read_text().split(),tests(),{})
    if stage in ('all','join'):
        from lead_join import check_join
        report['rungs'][1]['lead_join']=check_join(tmp,laser)
        result=run(sys.executable,'-B','oracle/effects_join.py')
        print(result,flush=True)
        passed,total=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
        assert passed==total>0
        report['rungs'][2]['fields_join']=dict(command='python3 -B oracle/effects_join.py',tests=passed)
    if stage in ('all','mutations'):
        report['rungs'][2]['audit_mutations']=semantic(run)
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as worker:
        pending = worker.submit(faults) if stage in ('all','mutations') else None
        # The admission scene is specific to the generator. Restore the
        # pinned sources once for the harvest and all integration tests.
        if stage in ('all','generated'):
            from probes import generated
            report['rungs'][2]['generated']=generated()
        if stage in ('all','oracle'):
            report['rungs'][2]['harvest']=verify_reference()
        if stage in ('all','integrated'):
            from adapter_run import integrate
            from overlay import env
            report['rungs'][3]=dict(RUSTFLAGS=env['RUSTFLAGS'],results=integrate(report['rungs'][2]))
        if pending:
            report['rungs'][2]['kmutate']=pending.result()
    path=P('evidence.json') if stage=='all' else tmp/(stage+'.json')
    path.write_text(json.dumps(report,indent=2)+'\n')
    if 3 in report['rungs']:
        if any(item['exit'] for item in report['rungs'][3]['results'].values()):
            sys.exit('Integrated tests failed. See '+str(path))
if __name__=='__main__':
    main()
