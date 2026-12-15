import hashlib, json, os, platform, re, subprocess, sys
import join, vectors, reference, verify
from pathlib import Path

tmp = Path(os.environ['TMPDIR'])
rust = Path(os.environ['RUST_TREE'])
src = rust / 'engine/core-engine/src'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
report = dict(host=platform.platform(), rungs={str(i):{} for i in (1,2,3)}, commands=[])

def run(*cmd, cwd=None, fail=False):
    report['commands'].append(' '.join(map(str,cmd)).replace(str(tmp),'$TMPDIR').replace(laser,'$LASER'))
    p = subprocess.run(cmd, cwd=cwd, text=True, stderr=subprocess.STDOUT, stdout=subprocess.PIPE)
    if fail:
        assert p.returncode and 'FAIL test_ce_' in p.stdout, p.stdout[-1200:]
    elif p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def build(name, body):
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',body,re.M)
    assert len(declarations)==len(set(declarations)), 'duplicate declaration'
    path = tmp / (name+'.lsrk')
    path.write_text(body)
    stats = report['rungs']['1'][name] = {}
    for target in ['native64','wasm32']:
        flags = ['--lean','--target='+target]
        v = json.loads(run(laser,'verify',path,*flags,'--json'))
        assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4'
        n = v['lean_approved_sites']
        stats[target] = dict(approved=n,residual=v['lean_total_sites']-n,functions=v['total_fns'])
        out = ['--emit-abi',tmp,'--static-lib',tmp/f'lib{name}.a'] if target=='native64' else ['-o',tmp/f'{name}.wasm',
            '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576']
        run(laser,'build',path,*flags,'--release',*out)
    print(name,stats)

def replay(name, body, tests, vectors, faults):
    path=tmp/(name+'_tests.lsrk')
    path.write_text(body+'\n'+tests)
    result=run(laser,'test',path)
    print(result[-300:])
    a,b=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert a==b and a>0
    wasm=path.with_suffix('.wasm')
    run(laser,'build',path,'--lean','--target=wasm32','--release','-o',wasm,
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576')
    assert int(run('node','oracle/wasm.js',wasm))==a
    for before,after in faults:
        assert body.count(before)==1, before
        path.write_text(body.replace(before,after)+'\n'+tests)
        run(laser,'test',path,fail=True)
    path.write_text(body+'\n'+tests)
    report['rungs']['2'][name]=dict(tests=a,wasm=a,vectors=vectors,refused=faults)

def clamp():
    body=Path('clock_arm.lsrk').read_text().split('const CE_STATE_PLAIN')[0]
    build('clock',body)
    # Exercise the exact private function with the pin's cap, live clock and seek inputs.
    state=(rust/'engine/core-plan/src/state.rs').read_text()
    cap=re.search(r'pub const MAX_CLOCK: .*;',state)[0]
    fn=re.search(r'pub\(super\) fn clamp_clock.*?\n}',(src/'clock_arm.rs').read_text(),re.S)[0]
    (tmp/'reference.rs').write_text(cap+'\n'+fn)
    seek=(src.parent/'tests/contract.rs').read_text().split('fn large_seek_clock_advance')[1]
    bad=seek.split('for bad in [')[1].split(']')[0].replace('exact_core_plan::','reference::')
    live=re.search(r'Cell::new\(([0-9_.]+)\)',(src/'failure_tests.rs').read_text().split('fn open_samples_live_clock_lent_before_open')[1])[1]
    harness=Path('oracle/clamp.rs').read_text()+f'fn cases()->Vec<f64>{{vec![{bad} {live}, -0., 0., 9., 10., 19., reference::MAX_CLOCK]}}'
    (tmp/'clamp.rs').write_text(harness)
    run('rustc','--edition=2021','-O',tmp/'clamp.rs','-L',tmp,'-lstatic=clock','-o',tmp/'clamp')
    if mode=='bench':
        print(run(tmp/'clamp','bench').split('clamp ')[1])
        return
    raw=run(tmp/'clamp')
    file=Path('oracle/clamp.tsv')

    assert raw==file.read_text()
    tests=''
    for i,line in enumerate(raw.rstrip('\n').split('\n')):
        x,y,z=line.split()
        if i%8==0: tests+=f'@export_abi\npub fn test_ce_clamp_{i}() -> bool:\n'
        tests+=f'\tif f64_to_bits(ce_clamp_clock(sample: f64_from_bits(0x{x}), floor: f64_from_bits(0x{y})))!=0x{z}: return false\n'
        if i%8==7 or i+1==len(raw.rstrip('\n').split('\n')): tests+='\treturn true\n'
    replay('clock',body,tests,len(raw.rstrip('\n').split('\n')),[('sample>=floor','sample>floor'),('sample<=CE_STATE_MAX_CLOCK','sample<CE_STATE_MAX_CLOCK')])

parts=['refusal','journal','state','clock_arm']

def main():
    body=join.join(parts)
    report['joined_sha256']=hashlib.sha256(body.encode()).hexdigest()
    if mode=='build':
        build('state_k',body)
        return
    report['base_snapshot']=max(p.name for p in Path('../../../base/snapshot').glob('[0-9][0-9][0-9]'))
    report.update(verify.identity(rust,laser,run))
    if mode=='bench':
        clamp()
        return
    if mode=='mutations':
        subprocess.run(['oracle/mutate.sh',*parts],check=True)
        return
    if mode not in ('all','differential','replay'):
        raise SystemExit('expected build, bench, differential, replay, mutations, or no arguments')
    raw=Path('oracle/vectors.tsv').read_text()
    ulps=[abs(int(row[3])-int(row[4])) for row in map(str.split,raw.rstrip('\n').split('\n')) if row[0]=='metric']
    report['ceilf_scaled']=dict(samples=len(ulps),libm='0.2.16',platform_differences=sum(n!=0 for n in ulps),max_ulp=max(ulps))
    if mode!='replay':
        report['commands'].append('cargo test --offline --locked -p exact-core-engine --lib state_oracle::state_vectors')
        assert reference.harvest(rust,tmp)==raw, 'changed oracle/vectors.tsv'
    clamp()
    build('state_k',body)
    (tmp/'escape.rs').write_bytes(Path('oracle/escape.rs').read_bytes())
    run('rustc','--edition=2021','-O',tmp/'escape.rs','-o',tmp/'unicode_table')
    assert run(tmp/'unicode_table')==Path('support/escapes.lsrk').read_text()
    run('rustc','--edition=2021','-O','--cfg','compare',tmp/'escape.rs','-o',tmp/'cmpescape','-L',tmp,'-lstatic=state_k')
    run(tmp/'cmpescape')
    report['debug_escape_scalars']=0x110000-0x800
    (tmp/'generated.rs').write_bytes(Path('oracle/generated.rs').read_bytes())
    run('rustc','--edition=2021','-O',tmp/'generated.rs','-o',tmp/'generated','-L',tmp,'-lstatic=state_k')
    stream=[] if mode=='replay' else [tmp/'vectors.values']
    counts=run(tmp/'generated',*stream)
    print(counts.strip())
    report['generated']={k:int(v) for k,v in map(str.split,counts.splitlines())}
    assert set(report['generated'])==({'debug','visits','journal'} if stream else {'debug','visits'})
    assert all(n>=1000000 for n in report['generated'].values())
    for name in parts:
        tests,n=getattr(vectors,name)(raw)
        assert n>0
        replay(name,join.join([name],tests),tests,n,vectors.faults[name])
    assert sum(report['rungs']['2'][name]['vectors'] for name in parts)==len(raw.rstrip('\n').split('\n'))
    report['rungs']['2']['arms']=['Native -O3','ASan/UBSan forced checks','Pilot','Wasm32']
    print('differential passed')
    checkpoint = 'replay.json' if mode=='replay' else 'differential.json'
    (tmp/checkpoint).write_text(json.dumps(report,indent=2)+'\n')
    if mode=='all':
        from adapter.run import integrated
        report['rungs']['3']=integrated(rust,tmp)
        from adapter.skip import probe
        report['adapter_bypass']=probe(tmp)
        report['rung']=3 if report['rungs']['3']['passed'] else 2
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    if mode=='all' and not report['rungs']['3']['passed']:
        raise SystemExit('Rung 3 blocked. See evidence.json for the compiler and test failures.')

if __name__=='__main__': main()
