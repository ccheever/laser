from results import checked
import csv, hashlib, json, os, platform, re, shlex, subprocess, sys, shutil
from pathlib import Path
from artifacts import executable

root=Path.cwd()
work=Path(os.environ['TMPDIR'])
laser=os.environ['LASER']
mode=sys.argv[1:] or ['check']
bench=mode==['bench']
full=mode==['check']
report=work/('bench.json' if bench else 'evidence.json' if full else 'trial.json')
ev=dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'], exact3=os.environ['EXACT3_PIN'],
        rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),host=platform.platform(),
        rungs={},passed=False)
def save():
    report.write_text(json.dumps(ev,indent=2)+'\n')
def run(rung,*cmd,cwd=work,fail=False,observe=False):
    def short(s):
        return s.replace(os.environ['CARGO_TARGET_DIR']+'/release','$CARGO_TARGET_DIR/release').replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$CRATE').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    group=ev['rungs'].setdefault(str(rung),[])
    row=dict(command=short(shlex.join(map(str,cmd))),cwd=short(str(cwd)))
    group.append(row)
    print(row['command'][:200],flush=True)
    save()
    p=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=cwd)
    (work/f'{rung}-{len(group)}.log').write_text(p.stdout)
    row['exit']=p.returncode
    if not observe and bool(p.returncode)!=fail:
        row['output']=short(p.stdout[-2600:])
        save()
        sys.exit(row['output'] or 'unexpected exit')
    save()
    return row,p.stdout
cargo=['--offline','--locked','--release']
def record():
    run(2,'rustc','-O',root/'oracle/zprobe.rs','-o','zprobe')
    row,probe=run(2,'./zprobe')
    row['zero_bits']=probe.splitlines()
    assert len(row['zero_bits'])==4
    (work/'zeros.txt').write_text(probe)
    run(2,'python3','oracle/harvest.py',cwd=root)
    row,data=run(2,'cargo','run',*cargo,'-q','-p','exact-sdui-host','--example','sh_record',cwd=work/'stock')
    (work/'recorded.lsrk').write_text(data)
    row['fixture_frames']={name:int(n) for name,n in re.findall(r'^// (\w+) frames (\d+)$',data,re.M)}
    tests=Path(os.environ['RUST_TREE'])/'sdui/host/tests'
    cases=[name for path in tests.glob('*.rs') for name in re.findall(r'#\[test\]\s+fn (\w+)\(',path.read_text())]
    assert cases and sorted(row['fixture_frames'])==sorted(cases)
    row['observations']=data.count(': return false')
    row['prj1_writer_cases']=re.findall(r'if not sh_large_scene\(([^)]+)\)',data)
    assert len(row['prj1_writer_cases'])==3
    row,data_target=run(2,'cargo','run',*cargo,'-q','-p','exact-sdui-host','--example','sh_record','--','domains',cwd=work/'stock')
    arch={'arm64':'aarch64','aarch64':'aarch64','x86_64':'x86_64'}[platform.machine()]
    name=f'domains_{arch}.lsrk'
    (work/name).write_text(data_target)
    row.update(target=arch,domains=data_target.count('return sh_zero_domain('))
    if mode==['record']: return
    assert row['domains']==8 and data_target==Path('oracle',name).read_text(),name
    if data!=Path('oracle/vectors.lsrk').read_text():
        sys.exit('Reference changed, inspect recorded.lsrk')
if mode==['record'] or full or bench:
    record()
    if mode==['record']: sys.exit()
if full:
    from sweep import verify
    ev['sweeps']=verify()
    tree=Path(os.environ['RUST_TREE'])
    rows=list(csv.DictReader(Path('coverage.csv').read_text().splitlines()))
    files={p.relative_to(tree).as_posix() for folder in ('src','tests','examples')
           for p in (tree/'sdui/host'/folder).rglob('*.rs')}
    assert sorted(r['rust_path'] for r in rows)==sorted(files)
    for row in rows:
        path=tree/row['rust_path']
        assert int(row['rust_lines'])==path.read_bytes().count(b'\n'),path
        if 'tests' in path.parts[-2:]:
            assert row['kind']=='test' and row['status']=='replayed',row
    for path in Path('../..').rglob('coverage.csv'):
        if path.resolve()==root/'coverage.csv': continue
        for row in csv.DictReader(path.read_text().splitlines()):
            assert row.get('rust_path') not in files,(path,row)
    ev['coverage']={'files':len(files),'lines':sum(int(r['rust_lines']) for r in rows)}
    row,log=run(1,'python3','../../base/refresh.py','vendor/base',cwd=root)
    row['snapshots']=log.replace(str(root),'$CRATE').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').splitlines()
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        if path.parts[1]!='base': assert path.read_bytes()==(Path('../..')/path.relative_to('vendor')).read_bytes(),path
from join import joined,focused
code=joined(True)
(work/'host.lsrk').write_text(code)
tests=Path('oracle/stream.lsrk').read_text()+'\n'+Path('oracle/replay.lsrk').read_text()+'\n'+Path('oracle/vectors.lsrk').read_text()
for arch in ('aarch64','x86_64'):
    tests+='\n'+Path('oracle',f'domains_{arch}.lsrk').read_text()
if mode in (['sample'],['replay']): tests+='\n'+Path('oracle/edges.lsrk').read_text()
test_code=joined(True,tests)
(work/'suite.lsrk').write_text(test_code+'\n'+tests)
ev['sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
              for p in (work/'host.lsrk',work/'suite.lsrk',root/'oracle/edges.lsrk')}
wasm=bool(shutil.which('wasm-ld') and shutil.which('node'))
focus=mode[0]=='focus'
if focus:
    group={'chart':'chart|zero_|scrub|plot_|scatter_|label_limit',
           'prj1':'prj_|projection|sandbox_|text_limit|delta_|assignment_limit|island_tags'}[mode[1]]
    names=re.findall(r'^pub fn (test_sh_(?:'+group+r')\w*)\(',tests,re.M)
    (work/'suite.lsrk').write_text(focused(test_code+'\n'+tests,names))
    if not wasm:
        row,log=run(2,laser,'test','suite.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000','--json')
        checked(row,log,work/'suite.lsrk')
    else:
        exports=['laser_'+name for name in names]
        run('sample',laser,'build','suite.lsrk','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=8388608',*[v for name in exports for v in ('--wasm-export',name)])
        row,log=run('sample','env','SH_WASM=suite.wasm','node',root/'oracle/wasm.mjs',*exports)
        row['passed']=log.count('passed')
        assert row['passed']==len(names)>0
    ev['passed']=True
    save()
    sys.exit()
if mode==['sample'] and not wasm: mode=['replay']
if mode==['sample']:
    names=['laser_'+name for name in re.findall(r'^pub fn (test_sh_\w+)\(',tests,re.M)]
    run('sample',laser,'build','suite.lsrk','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=8388608','--wasm-export','laser_probe_sh_publish',*[v for name in names for v in ('--wasm-export',name)])
    row,log=run('sample','node',root/'oracle/wasm.mjs',*names)
    row['loan_checks']=log.count('checked loan')
    assert row['loan_checks']==3
    row['passed']=log.count('passed')
    assert row['passed']==len(names)>0
    ev['passed']=True
    save()
    sys.exit()
def replay(name,expected=None):
    row,log=run(2,laser,'test',name+'.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000','--json',fail=expected is not None)
    checked(row,log,work/(name+'.lsrk'),expected)
    return row['results']
if not bench:
    replay('suite')
    if mode==['replay']:
        ev['passed']=True
        save()
        sys.exit()
    for i,line in enumerate(Path('oracle/mutations.tsv').read_text().splitlines()):
        old,new,test=line.split('\t')
        # The JNI name length and the PRJ1 assignment count both saturate
        # at u16::MAX. Mutate only the named writer in this regression.
        body=Path('prj1.lsrk').read_text() if test=='test_sh_assignment_limit' else test_code
        assert new!=old and body.count(old)==1 and test_code.count(body)==1,old
        fault=test_code.replace(body,body.replace(old,new))+'\n'+tests
        (work/'fault.lsrk').write_text(focused(fault,[test]))
        result=replay('fault',test)
        ev['rungs']['2'][-1]['mutation']=[old,new,test]
        assert test in str(result['failures']),result
    run(1,laser,'verify','host.lsrk','--lean','--target=native64')
row,log=run(1,laser,'build','host.lsrk','--release','--lean','--target=native64','--emit-abi','abi','--static-lib','abi/libhost.a')
n,total=map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups())
row.update(approved=n,residual=total-n)
if full and not wasm:
    ev['wasm_unavailable']=[tool for tool in ('wasm-ld','node') if not shutil.which(tool)]
    print("Wasm skipped, missing",ev['wasm_unavailable'],flush=True)
if not bench and wasm:
    names=['laser_'+name for name in re.findall(r'^pub fn (test_sh_\w+)\(',tests,re.M)]
    row,log=run('wasm',laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=8388608','--wasm-export','laser_probe_sh_publish',*[v for name in names for v in ('--wasm-export',name)])
    n,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    row.update(approved=n,residual=total-n)
    row,log=run('wasm','node',root/'oracle/wasm.mjs',*names)
    row['loan_checks']=log.count('checked loan')
    assert row['loan_checks']==3
    row['passed']=log.count('passed')
    assert row['passed']==len(names)>0

if bench:
    os.environ['SH_ABI']=str(work/'abi')
    ref=work/'stock'
    shutil.copyfile('oracle/bench.rs',ref/'sdui/host/examples/sh_bench.rs')
    _,log=run('bench','cargo','rustc',*cargo,'--message-format=json','-p','exact-sdui-host','--example','sh_bench','--','-Lnative='+str(work/'abi'),cwd=ref)
    row,log=run('bench',executable(log,'sh_bench'))
    row.update(columns='calls rust_ns k_ns checksum',samples=[x for x in log.splitlines() if x.startswith('pair ')],workload='role lookup',heap_bytes_per_lookup=0)
    assert len(row['samples'])==7
    print(log)
    save()

if full:
    from compare import compare
    compare(run,root,work)
    from integrate import integrate
    integrate(run,root,work,wasm)
ev['passed']=True
save()
