"""Rebuild from K and compare the committed streams with a fresh Rust harvest."""
from test_report import checked
from sweeps import sweep
import verify
import proof
import contract_driver
import overlay
from assemble import assemble
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess as sp
import sys
import tempfile

env = os.environ
tree = overlay.tree
src = tree / 'semantics/difftest/src'
root = Path.cwd()
sys.path.insert(0,str(root))
laser = env['LASER']
build = Path(tempfile.mkdtemp(prefix='dt_', dir=env['TMPDIR']))
evidence = dict(exact3=env['EXACT3_PIN'], compiler=env['K_PIN'],
                rustc=sp.check_output(['rustc','--version'],text=True).strip(),
                host=platform.platform(), commands=[], modules={})

def run(*cmd, suite=False, cwd=root):
    text = ' '.join(map(str,cmd))
    for name,val in [('LASER',laser),('BUILD',build),('RUST_TREE',tree),('ROOT',root),
                     ('CARGO_TARGET_DIR',env['CARGO_TARGET_DIR'])]:
        text = text.replace(str(val),'$'+name)
    evidence['commands'].append(text)
    result = sp.run(cmd, stdout=sp.PIPE, stderr=sp.PIPE, cwd=cwd)
    if suite:
        return result
    if result.returncode == 0:
        return result.stdout
    print(result.stdout[-8000:].decode(errors='replace'), result.stderr[-4500:].decode(errors='replace'))
    raise RuntimeError(text)

def reference():
    lib = build/'librng.rlib'
    run('rustc','--edition','2021','--crate-name','rng','--crate-type','rlib','-O',
        src/'rng.rs','-o',lib)
    run('rustc','--edition','2021','-O','oracle/rng.rs','--extern',f'rng={lib}',
        '-o',build/'rng_ref')
    got = run(build/'rng_ref')
    assert got == Path('oracle/rng.tsv').read_bytes(), 'Rust streams changed'
    evidence['streams'] = len(got.splitlines())
    evidence['stream_sha256'] = hashlib.sha256(got).hexdigest()

faults = {
    'rng': [('0x9e3779b97f4a7c15','0x9e3779b97f4a7c16'),
            ('if n==0: return 0','if n==0: return dt_rng_next_u64(edit state:)'),
            ('+(middle>>32)','+0'), ('<num','<=num'), ('count))','count-1))'),
            ('lo)+%1','lo)+%2'), ('if r<weights','if r<=weights'),
            ('return weights.len-1','return 0')],
    'state_path': [('s[p]==34','s[p]==35'),
                   ('s[p]==110 and s.len-p>=17','s[p]==110 or s.len-p>=17'),
                   ('while ty<types.len/7:', 'while ty<=types.len/7:'),
                   ('s[j]==92','s[j]==93'),
                   ('if depth>=PLAN_MAX_VALUE_DEPTH: return 0\n\t\t\t\tstack','if depth>=63: return 0\n\t\t\t\tstack'),
                   ('part[0]==48','part[0]==49'),
                   ('if kind==4:', 'if kind==3:'),
                   ('if kind==6:', 'if kind==7:'),
                   ('dot<line.len-n','dot>line.len-n')],
    'census': [('word: b"Trap")','word: b"Trapped")'),
               ('if cmp==0:', 'if cmp==1:'),
               ('c<=90','c<90'),
               ('if text.eq_at(r+2,reason):', 'if true:'),
               ('totals.len>=7','totals.len>7'),
               ('if base_validate(text.tail(offset).take(end-offset))!=as_u64(end-offset):', 'if false:'),
               ('if commits>1:', 'if commits>0:'),
               ('if omitted: totals[9]+=1','if omitted: totals[9]+=2'),
               ('if not ran and dt_census_attributed','if ran and dt_census_attributed'),
               ('if cls!=5 and cls!=6','if cls!=5 and cls!=4'),
               ('totals[6]==0','totals[6]!=0')],
    'mirror': [('n-(limit-pos)','n-(limit-pos)+1'),
               ('(raw&64)!=0','(raw&32)!=0'),
               ('if bit==2:', 'if bit==3:'),
               ('if (fields&1)!=0:', 'if true:'),
               ('while j>at:', 'while false:'),
               ('if size!=0:', 'if false:'),
               ('if nodes[a+2]>=end:', 'if false:'),
               ('if c.error!=0: return false\n\t\tlet value', 'if c.error!=0: return true\n\t\tlet value'),
               ('if stack.len<2:', 'if stack.len<=2:'),
               ('a==head[0]*8 or nodes[a]!=slot', 'a==head[0]*8 and nodes[a]!=slot'),
               ('if b.len>dst.len-pos:', 'if false:'),
               ('if kind==0:\n\t\t\t\tn=dt_m_read','if kind==1:\n\t\t\t\tn=dt_m_read'),
               ('let removed=tag==3','let removed=tag==2'),
               ('let update=tag==2','let update=tag==3'),
               ('generation: nodes[a+2]','generation: nodes[a+1]'),
               ('if index>n or remove>n-index','if index>=n or remove>n-index'),
               ('nodes[p+7]==0','nodes[p+7]!=0'),
               ('if edges[p]!=1:', 'if edges[p]!=0:')]
}

def check_unit(name):
    source = build/(name+'.lsrk')
    source.write_text(assemble(build,[name]))
    abi = build / ('abi_'+name)
    obj = build / ('lib'+name+'.a')
    result = json.loads(run(laser,'build',source,'--lean','--release','--emit-abi',abi,
                            '--static-lib',obj,'--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    stats = evidence['modules'][name] = dict(approved=result['lean_approved'],
        residual=result['lean_total']-result['lean_approved'],
        source_sha256=hashlib.sha256(source.read_bytes()).hexdigest())
    if name == 'rng' and sys.argv[1:]!=['k']:
        env['DT_RNG'] = str(abi/'rng.rs')
        run('rustc','--edition','2021','oracle/guard.rs','-L',build,'-l','static=rng','-o',build/'guards')
        stats['guard_cases'] = len(run(build/'guards').splitlines())
    replay = build/(name+'_test.lsrk')
    program = run('python3','-B','oracle/replay.py',name,build).decode()
    replay.write_text(program)
    test = json.loads(run(laser,'test',replay,'--json'))
    checked(test,replay)
    assert test['ok'] and test['passed'] and len(test['arms'])==3
    stats.update(tests=test['passed'], arms=test['arms'])
    wasm = replay.with_suffix('.wasm')
    run(laser,'build',replay,'--target=wasm32','--release','--lean','-o',wasm,'--json')
    stats['wasm_tests'] = int(run('node','oracle/wasm.js',wasm))
    assert stats['wasm_tests'] == stats['tests']
    stats['refused'] = sweep('lead', name, replay, faults[name])
    print(name,stats,flush=True)

def bench():
    src = build/'speed.lsrk'
    src.write_text(Path('lead/rng.lsrk').read_text()+Path('oracle/bench.lsrk').read_text())
    run(laser,'build',src,'--lean','--release','--emit-abi',build/'speed',
        '--static-lib',build/'libspeed.a')
    env['DT_RNG'] = str(build/'speed/speed.rs')
    run('rustc','--edition','2021','-O','oracle/bench.rs','--extern',f'rng={build}/librng.rlib',
        '-L',build,'-l','static=speed','-o',build/'sample')
    print('million_below pair arm ns max_rss_kib checksum')
    checksums = set()
    for i in range(10):
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            log = build/'rss'
            mac = platform.system() == 'Darwin'
            args = ['-l'] if mac else ['-f','%M']
            result = run('/usr/bin/time',*args,'-o',log,build/'sample',arm)
            digest, ns = result.decode().split()
            checksums.add(digest)
            assert len(checksums)==1
            rss = log.read_text().strip()
            if mac:
                rss = int(next(line.split()[0] for line in rss.splitlines() if 'maximum resident' in line))//1024
            if i: print(i, arm, ns, rss, digest)

def main():
    portable = sys.argv[1:] == ['k']
    if not portable:
        reference()
    if sys.argv[1:] == ['bench']:
        return bench()
    syntax=Path('../../contract/syntax')
    generated=build/'syntax'
    generated.mkdir()
    for part in ('action','guard','source'):
        run(sys.executable,'-B',f'shared/{part}-vendor.py',generated.resolve(),cwd=syntax)
    for path in Path('vendor').rglob('*.lsrk'):
        target=Path('../..')/path.relative_to('vendor')
        if target.parent==syntax/'shared' and path.stem in ('action_kernel','guard_kernel','grammar'):
            target=generated/path.name
        if path.parent.name=='base':
            latest=max(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
            target=latest/path.name
            assert target.read_bytes()==path.read_bytes(),(path,latest.name)
            print(path,'snapshot',latest.name)
            evidence.setdefault('base',{})[path.name]=latest.name
        assert target.read_bytes()==path.read_bytes(),path
    evidence['checked_provider']=proof.probe(run,build/'proof')
    print('Contract provider',evidence['checked_provider'],flush=True)
    evidence['driver_provider']=contract_driver.probe(run,build/'contract_driver')
    print('Contract requests',evidence['driver_provider'],flush=True)
    evidence['library']=verify.build_all(run,build)
    print(evidence['library'],flush=True)
    if portable:
        for unit in faults:
            check_unit(unit)
        return
    # Sibling checkouts can reuse this Cargo target and its mutable copy
    # of the pinned workspace. Serialize only the overlay's lifetime.
    with open(env.get('DT_CHECK_LOCK',overlay.base/'integration.lock'),'a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        integration()

def integration():
    overlay.prepare()
    if sys.argv[1:2]==['integration']:
        evidence['integration']=verify.integrated(run,build)
        report=Path(os.environ['TMPDIR'])/('dt-'+sys.argv[2]+'-integration.json')
        report.write_text(json.dumps(evidence,indent=2)+'\n')
        if not evidence['integration']['ok']:
            sys.exit('Integration failed. See '+str(report))
        return
    evidence['oracle']=verify.capture(run,build)
    print(evidence['oracle'],flush=True)
    for unit in faults:
        check_unit(unit)
    evidence['integration']=verify.integrated(run,build)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if not evidence['integration']['ok']:
        sys.exit('Integration failed. See evidence.json for the adapter and stock test results.')

if __name__ == '__main__':
    try:
        main()
    finally:
        shutil.rmtree(build)
