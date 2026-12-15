import gzip, re, json, os, platform, subprocess, sys, tempfile
from pathlib import Path
from collections import Counter

env=os.environ
root=Path(__file__).resolve().parents[1]
work=Path(env['CARGO_TARGET_DIR']).resolve()/'ast_work'
work.mkdir(parents=True,exist_ok=True)
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
evidence=dict(compiler=env['K_PIN'],reference=env['EXACT3_PIN'],host=platform.platform(),
              rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),checks=[])
def run(*args, cwd=root, capture=False, fail=False, log=None):
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE if capture or log else None,stderr=subprocess.STDOUT if log else None)
    if log:
        (work/log).write_text(p.stdout)
    if (p.returncode==0)==fail:
        print((p.stdout or '')[-2500:])
        raise SystemExit(f'unexpected exit {p.returncode} running {args[0:3]}')
    return p.stdout or ''

def join(dest, vectors=None):
    run(sys.executable,'oracle/replay.py',dest,*([vectors] if vectors else []))

vectors=root/'oracle/vectors.tsv'
if mode=='replay':
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        replay=Path(tmp)/'probe.lsrk'
        join(replay,vectors)
        run(laser,'test',replay)
    sys.exit()

library=work/'ast.lsrk'
join(library)
run(laser,'build',library,'--release','--lean','--emit-abi',work,'--static-lib',work/'libast.a',log='build.log')
run('rustc','--edition=2021','--crate-type=rlib',work/'ast.rs','-L',work,'-lstatic=ast','-o',work/'libast.rlib')
if mode=='build':
    sys.exit()
if mode!='portable':
    rust=Path(env['RUST_TREE']).resolve()
    env['AST_CASES']=str(rust/'apple/stamp/tests/stamp_tests.rs')
    cargo=['cargo','rustc','--offline','--locked','-p','exact-apple-stamp','--lib','--message-format=json','--','-Copt-level=3']
    from fixtures import fixtures
    fixtures(rust,work)
    # Keep the two graphs independent even when package IDs are identical.
    target=env['CARGO_TARGET_DIR']
    env['CARGO_TARGET_DIR']=str((Path(target)/'ast-reference').resolve())
    artifacts=run(*cargo,cwd=rust,capture=True)
    env['CARGO_TARGET_DIR']=target
    libs={}
    dirs=set()
    for line in artifacts.splitlines():
        msg=json.loads(line)
        if msg['reason']=='compiler-message':
            print(msg['message']['rendered'])
        for filename in msg.get('filenames', []):
            path=Path(filename)
            dirs.add(path.parent)
            if path.suffix=='.rlib':
                libs[msg['target']['name']]=path
    deps=[f'-Ldependency={d}' for d in sorted(dirs)]
    for name in 'exact_apple_stamp exact_vector exact_plan exact_core_plan exact_schema exact_module_schema exact_toolchain_api contract tempfile serde_json sha2 exact_plan_kernel_helpers'.split():
        deps+=['--extern',f'{name}={libs[name]}']
    exe=work/'harvest'
    run('rustc','--edition=2021','-Aunused_imports',*(['-O'] if mode=='bench' else []),*deps,'--extern',f'ast={work}/libast.rlib','oracle/harvest.rs','-o',exe)
    if mode=='bench':
        import resource
        pairs=[]
        print('manifest impacts, ns and peak process RSS (KiB on Linux, bytes on Darwin)')
        for i in range(7):
            pair={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                with tempfile.TemporaryFile() as f:
                    p=subprocess.Popen([exe,arm],stdout=f)
                    _,status,usage=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                    assert p.returncode==0
                    f.seek(0)
                    ns,n,total=map(int,f.read().split())
                pair[arm]=dict(ns=ns,rss=usage.ru_maxrss,calls=n,checksum=total)
            assert pair['k']['checksum']==pair['rust']['checksum']
            print(pair)
            pairs.append(pair)
        (root/'baseline.json').write_text(json.dumps(dict(host=platform.platform(),pairs=pairs),indent=2)+'\n')
        sys.exit()
    
    trace=Path(env['AST_TRACE'])
    trace.unlink(missing_ok=True)
    stdout=run(exe,capture=True)
    actual=''.join(line[2:] for line in stdout.splitlines(keepends=True) if line.startswith('V\t'))
    trace_rows=Counter(json.loads(row)[0] for row in trace.read_text().splitlines())
    assert trace_rows['case']==21
    evidence['harvest']=trace_rows
    (work/'vectors.tsv').write_text(actual)
    if mode=='harvest':
        sys.exit()
    assert trace.read_bytes()==gzip.decompress((root/'oracle/trace.jsonl.gz').read_bytes()), 'trace differs'
    assert actual==vectors.read_text(), 'Rust vectors differ, compare with ast_work/vectors.tsv'
    counts=Counter(line.split('\t')[0] for line in actual.splitlines())
    evidence['checks'].append(dict(rung=2,commands=[' '.join(cargo),'rustc -O oracle/harvest.rs','harvest | cmp - oracle/vectors.tsv'],vectors=counts))
else:
    counts=Counter(line.split('\t')[0] for line in vectors.read_text().splitlines())
    evidence['reference_run']='committed vectors only'
replay=work/'suite.lsrk'
join(replay,vectors)
run(laser,'test',replay,log='replay.log')
print((work/'replay.log').read_text()[-400:])
tests=replay.read_text().count('pub fn test_ast_')
evidence['checks'].append(dict(rung=2,command='laser test suite.lsrk',tests=tests,vectors=counts,arms=['O3','ASan/UBSan','Pilot']))
for target in ['native64','wasm32']:
    info=json.loads(run(laser,'verify',library,'--target='+target,'--lean','--json',capture=True))
    approved=info['lean_approved_sites']
    residual=info['lean_total_sites']-approved
    evidence['checks'].append(dict(rung=1,command=f'laser verify ast.lsrk --target={target} --lean --json',approved=approved,residual=residual))
run(laser,'build',replay,'--release','--lean','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',work/'suite.wasm',log='wasm.log')
run('node','oracle/run.js',work/'suite.wasm',str(tests))
evidence['checks'].append(dict(rung=2,command='laser build suite.lsrk --release --lean --target=wasm32 && node oracle/run.js suite.wasm',tests=tests))
for name,before,after in [('manifest_impact','return as_u32(table[tag])','return 0')]:
    mutant=work/'mutant.lsrk'
    src=replay.read_text()
    assert src.count(before)==1
    mutant.write_text(src.replace(before,after))
    log=run(laser,'test',mutant,fail=True,log=f'{name}.log')
    assert 'test_ast_' in log, log[-500:]
    evidence['checks'].append(dict(rung=2,command='laser test mutant.lsrk',refused=name,fault=[before,after]))
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(counts)
