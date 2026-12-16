"""One check for the standalone K library, differential oracle and package."""
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys

import answers
import requests as vectors
from integrate import integrated
from fixtures import verify
from join import join
from mutate import checks
from seeds import negative

if not __debug__:
    raise RuntimeError('verification requires Python assertions')

env = os.environ
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/'server'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
mode = sys.argv[1:]
report = dict(host=platform.platform(), commands=[])

def run(*args, cwd=None, data=None):
    cmd = shlex.join(list(map(str,args)))
    cmd = cmd.replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR')
    print(cmd,flush=True)
    report['commands'].append(cmd)
    result = subprocess.run(args,cwd=cwd,text=True,input=data,stdout=subprocess.PIPE)
    if result.returncode:
        (work/'failed.log').write_text(result.stdout)
        for line in result.stdout.splitlines():
            if line.startswith('{"reason":"compiler-message"'):
                diag=json.loads(line)['message']
                if diag['level']=='error': print(diag['rendered'])
        print(result.stdout[:1800],flush=True)
        result.check_returncode()
    return result.stdout

def function(name):
    return re.search(r'(?ms)^fn '+name+r'\(.*?^}',rust)[0]+'\n'

def oracle(name,code,data=None):
    path=work/(name+'.rs')
    path.write_text(code)
    run('rustc','--edition=2021','-Awarnings','-O',path,'-o',work/name)
    text=run(work/name,data=data)
    file=('requests' if name=='reader' else name)+'.tsv'
    (work/file).write_text(text)
    assert (Path('oracle')/file).read_text()==text, 'inspect '+str(work/file)
    return len(text.splitlines())

def native(raw):
    source=work/'server.lsrk'
    source.write_text(raw)
    proof=json.loads(run(laser,'verify',source,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    n=proof['lean_approved_sites']
    report['rung1']=dict(approved=n,residual=proof['lean_total_sites']-n)
    run(laser,'build',source,'--release','--lean','--emit-abi',work,'--static-lib',work/'libserver.a')

def bench():
    file=work/'bench.rs'
    file.write_text(function('is_safe_segment')+Path('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-Awarnings','-O',file,'-L',work,'-lstatic=server','-o',work/'bench')
    samples=run(work/'bench')
    print(samples)
    Path('bench.csv').write_text(samples)
    rss={'host':platform.platform(),'peak_rss_bytes':{},'compiler_pin':report['compiler_pin'],
         'rustc':report['rustc'],'workload':'segment validation, 1200000 names'}
    for variant in ('rust','k'):
        pid=os.posix_spawn(str(work/'bench'),['bench',variant],dict(env))
        _,status,usage=os.wait4(pid,0)
        assert status==0
        rss['peak_rss_bytes'][variant]=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
    print(rss)
    Path('memory.json').write_text(json.dumps(rss,indent=2)+'\n')

def wasm(suite):
    version=run('clang','-dumpversion').split('.')[0]
    host=re.search(r'(?m)^host: (.+)$',run('rustc','-vV'))[1]
    bin_dir=Path(run('rustc','--print','sysroot').strip())/'lib/rustlib'/host/'bin'
    linker=shutil.which('wasm-ld') or bin_dir/'rust-lld'
    for name in ['wasm-ld','wasm-ld-'+version]:
        if not (work/name).is_symlink(): (work/name).symlink_to(linker)
    path=env['PATH']
    env['PATH']=str(work)+os.pathsep+path
    try:
        module=work/'suite.wasm'
        run(laser,'build',suite,'--release','--lean','--target=wasm32',
            '--wasm-ld-arg','-zstack-size=2097152','-o',module)
        return int(run('node','oracle/wasm.js',module))
    finally:
        env['PATH']=path

def differential(raw):
    d=report['differential']={}
    d['segments']=oracle('segments',function('is_safe_segment')+Path('oracle/segments.rs').read_text())
    d['requests']=oracle('reader',vectors.reader(rust,function),vectors.corpus())
    d['responses_and_decode']=oracle('answers',answers.source(rust,function))
    run('rustc','--edition=2021','-Awarnings','-O','--cfg','compare',work/'reader.rs',
        '-L',work,'-lstatic=server','-o',work/'compare')
    d['generated']=json.loads(run(work/'compare','compare'))
    assert d['generated']==[1000000]*3
    tests=checks()
    suite=work/'suite.lsrk'
    suite.write_text(raw+'\n'+tests)
    result=json.loads(run(laser,'test',suite,'--json','--native-timeout-ms','3600000'))
    assert result['ok'] and result['passed']==tests.count('pub fn test_')>0
    assert [(e['path'],e['status']) for e in result['entries']]==[(str(suite),'complete')]
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    d.update(tests=result['passed'],arms=result['arms'])
    d['wasm']=wasm(suite)
    assert d['wasm']==d['tests']
    print(d,flush=True)
    report['negative_controls']=negative(raw,tests,work,laser,run)

def vendor():
    base=Path('../../base/snapshot')
    pin=max(p.name for p in base.iterdir() if p.is_dir() and p.name.isdigit())
    for f in Path('vendor').rglob('*.lsrk'):
        if f.parent.name=='base':
            source=base/pin/f.name
        else:
            source=Path('../..')/f.relative_to('vendor')
        assert f.read_bytes()==source.read_bytes(), f'vendor mismatch {f}'
    print('base snapshot',pin)
    report['base_snapshot']=pin

def saved_mutations():
    inventory=Path('oracle/mutations')
    rows=[]
    for source in sorted(Path('.').glob('*.lsrk')):
        file=inventory/(source.stem+'.tsv')
        header,*lines=file.read_text().splitlines()
        assert header==hashlib.sha256(source.read_bytes()).hexdigest()
        suite=list(csv.DictReader(lines,delimiter='\t'))
        assert len(suite)==40
        assert all(r['result'] in ('refused','equivalent','rechecked') for r in suite)
        rows.extend(suite)
    report['sweep']=dict(command='python3 -B oracle/sweep.py request state site wire board options',
        pin=(inventory/'compiler').read_text().strip(),seeded=len(rows),
        refused=sum(r['result']!='equivalent' for r in rows),
        equivalent=sum(r['result']=='equivalent' for r in rows))

assert mode in ([],['bench'],['portable'],['library'],['integrate'])
report['compiler_pin']=re.search('git=([a-f0-9]+)',run(laser,'--version'))[1]
assert report['compiler_pin']==env['K_PIN']
vendor()
raw=join()
report['source_sha256']=hashlib.sha256(raw.encode()).hexdigest()
if mode!=['integrate']:
    native(raw)
if mode==['library']:
    sys.exit()
report['rustc']=run('rustc','--version').strip()
tree=Path(env['RUST_TREE']).resolve()
report['rust_pin']=run('git','rev-parse','HEAD',cwd=tree).strip() if (tree/'.git').exists() else env['EXACT3_PIN']
assert report['rust_pin']==env['EXACT3_PIN']
rust=(tree/'studio/server/src/main.rs').read_text()
report['reference_sha256']=hashlib.sha256(rust.encode()).hexdigest()
if mode==['bench']:
    bench()
    sys.exit()
if mode!=['integrate']:
    differential(raw)
    (work/'portable.json').write_text(json.dumps(report,indent=2)+'\n')
if mode==['portable']:
    sys.exit()
if mode==['integrate']:
    saved=json.loads((work/'portable.json').read_text())
    for key in ['compiler_pin','source_sha256','rust_pin','reference_sha256','rustc','host']:
        assert saved[key]==report[key]
    report=saved
saved_mutations()
report['integration']=integrated(tree,work,run)
verify(work,report,run)
report['fixture_replay']['wasm']=wasm(work/'fixtures.lsrk')
assert report['fixture_replay']['wasm']==report['fixture_replay']['tests']
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
# A compatibility run is additional evidence. Preserve the upstream status.
if report['integration']['canvas']['exit']:
    print('Original canvas target failed. See evidence.json for its output.',file=sys.stderr)
    sys.exit(report['integration']['canvas']['exit'])
