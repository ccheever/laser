from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys
from overlay import harvest, here
from replay import emit

root=here.parent
parent=Path(os.environ.get('DR_PARENT',root.parent))
sys.path.insert(0,str(parent/'oracle'))
from join import library,joined,import_records
from deps import deps, services
from tool_identity import identity, require_unchanged
env=os.environ
laser=env['LASER']
target=Path(env['CARGO_TARGET_DIR']).resolve()
work=target/'design_rows'
work.mkdir(exist_ok=True,parents=True)
env['TMPDIR']=str(work)
tree=Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
commands=[]
initial=identity()
def run(*args,cwd=work):
    args=list(map(str,args))
    command=' '.join(args).replace(str(work),'$WORK').replace(str(target),'$TARGET').replace(laser,'$LASER')
    if tree: command=command.replace(str(tree),'$RUST_TREE')
    commands.append(command)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (cwd/f'log{len(commands)}' if 'KMUTATE_ROOT' in env else work/f'log{len(commands)}').write_text(p.stdout)
    if p.returncode:
        print(p.stdout[-4000:])
        sys.exit(f'{commands[-1]} returned {p.returncode}')
    return p.stdout

def source():
    inputs=[root/f for f in (root/'sources.txt').read_text().splitlines()]
    return import_records(library(extra=['number','table'])+'\n'+deps(standalone=True)+"\n"+services()+'\n'+'\n'.join(joined(f).expandtabs(2) for f in inputs))
def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def oracle():
    ref=target/'dr_ref'
    harvest(ref,tree)
    raw=work/'vectors.jsonl'
    raw.unlink(missing_ok=True)
    env['DESIGN_VECTORS']=str(raw)
    live=work/'live.tsv'
    live.unlink(missing_ok=True)
    env['DESIGN_LIVE']=str(live)
    log=run('cargo','test','--offline','--locked','-p','contract-lower','--lib','--','--test-threads=1',cwd=ref)
    rows=sorted(set(live.read_text().splitlines()))
    tests=sorted(set(r.split('\t')[0] for r in rows))
    expected=re.findall(r'test (theme::(?:rows|inherit)::tests::\w+) \.\.\. ok',log)
    embedded=sum((tree/'contract/lower/src/theme'/name).read_text().count('#[test]')
                 for name in ('inherit.rs','rows.rs'))
    assert len(tests)==embedded and tests==sorted(expected)
    global live_tests, harvested
    harvested=int(re.search(r"test result: ok. (\d+) passed",log)[1])
    live_tests=tests
    return raw.read_text()+''.join(r.split('\t')[1]+'\n' for r in rows)

def snapshot():
    snapshots=parent.parents[1]/'base/snapshot'
    newest=max(d for d in snapshots.iterdir() if d.name.isdigit())
    files={}
    for name in ['fields','text','checksum','radix','cursor','number','table']:
        path=parent/'vendor/base'/(name+'.lsrk')
        raw=path.read_bytes()
        assert raw==(newest/path.name).read_bytes(),path
        files[path.name]=hashlib.sha256(raw).hexdigest()
    print('base snapshot',newest.name,', '.join(files),flush=True)
    return dict(snapshot=newest.name,files=files)


def control_schema():
    # The K masks address these exact rows, including host fidelity and
    # diagnostic reasons. A reorder also invalidates the equivalence proofs.
    rows=json.loads((tree/'kernel/tables/schema.json').read_text())['controls']
    disabled=sum(1 << (i-1) for i,row in enumerate(rows) if row[0].endswith(':disabled'))
    fields=[i for i,row in enumerate(rows) if row[1]!='accent-color'
            and any(s.startswith('none:') for h,s in enumerate(row[2:]) if h!=5)]
    sha=digest(json.dumps(rows,separators=(',',':')))
    if (len(rows),fields,disabled,sha)!=(19,[13],2133,'7c06b096d9bd4207eb99c8f5ad206becbeef738c8e0fdcc34d995b64ee4298be'):
        raise ValueError('controls schema changed: review row masks, parameters and host fidelity')
    return dict(rows=len(rows),disabled=disabled,fields=fields,sha256=sha)


def main():
    version=run(laser,'--version').strip()
    commit=re.search(r'git=([a-f0-9]{40})',version)[1]
    assert commit==initial['pins']['laser']==env.get('K_PIN',commit),version
    initial['pins']['laser']=commit
    base=snapshot()
    print(version,flush=True)
    shutil.copyfile(parent/'types.lsrk',work/'types.lsrk')
    k=source()
    (work/'rows.lsrk').write_text(k)
    if sys.argv[1:]==['bench']:
        from bench import bench
        run(laser,'build','rows.lsrk','--release','--lean','--static-lib','librows.a','--emit-abi','abi')
        return bench(run,tree,target,work,here)
    if sys.argv[1:]==['k']:
        result=run(laser,'build','rows.lsrk','--release','--lean','--static-lib','librows.a','--emit-abi','abi')
        print(result,flush=True)
        require_unchanged(initial,'design rows K only')
        return
    schema=control_schema()
    committed=here/'vectors.jsonl'
    from samples import sample
    rerun=sys.argv[1:]==['sweep']
    if not rerun and sys.argv[1:]!=['harvest']:
        sample(root,work,False,k,committed.read_text())
    data=oracle()
    (work/'vectors.jsonl').write_text(data)
    if sys.argv[1:]==['harvest']: print('Fresh Rust records in',work/'vectors.jsonl')
    assert data==committed.read_text(),'Rust results drifted'
    tests=emit(k,data)+'\n'+(here/'negative.lsrk').read_text()
    tests+='\n'+(here/'storage.lsrk').read_text()
    tests+='\n'+(here/'ownership.lsrk').read_text()
    tests+='\n'+(here/'calls.lsrk').read_text()
    tests+='\n'+(here/'services.lsrk').read_text()
    tests+='\n'+(here/'providers.lsrk').read_text()
    tests+='\n'+(here/'typing.lsrk').read_text()
    tests+='\n'+(here/'loan.lsrk').read_text()
    tests+='\n'+(here/'authored.lsrk').read_text()
    tests+='\n'+(here/'answers.lsrk').read_text()
    tests+='\n'+(here/'preview.lsrk').read_text()
    tests+='\n'+(here/'checks.lsrk').read_text()
    count=tests.count('pub fn test_cl_design_rows_')
    (work/'suite.lsrk').write_text(k+tests)
    verified=run(laser,'verify','rows.lsrk','--lean')
    good,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verified).groups())
    print('Lean',good,total,flush=True)
    run(laser,'build','rows.lsrk','--release','--lean','--static-lib','librows.a','--emit-abi','abi')
    parity=json.loads(run(laser,'test','suite.lsrk','--pilot-fuel','200000000',
                          '--native-timeout-ms','3600000','--json'))
    assert parity['ok'] and parity['test_report_version']==2 and parity['entry_errors']==0
    assert parity['arms']==['native-o3','native-asan-ubsan','pilot']
    entry,=parity['entries']
    assert entry['path']=='suite.lsrk' and entry['status']=='complete'
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',k+tests,re.M)
    assert sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==sorted(names)
    all_tests=parity['passed']
    assert all_tests==len(names)==len(entry['tests']) and count
    print('3-arm parity',all_tests,'passed',flush=True)
    from seeds import exercise
    mutations=exercise(work,laser,k,tests)
    commands.append('$LASER test faults.lsrk --pilot-fuel 200000000')
    print(mutations,'targeted mutations refused on three arms',flush=True)
    # Wasm cannot export arena loans. Keep these shared helpers inside
    # the module, preserving all test bodies and slice-based row exports.
    wasm=k
    for helper in ('forma_materialize','forma_probe_fold'):
        decl='pub fn '+helper+'('
        assert wasm.count(decl)==1
        wasm=wasm.replace(decl,'fn '+helper+'(')
    (work/'wasm_suite.lsrk').write_text(wasm+tests)
    run(laser,'build','wasm_suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
    shutil.copyfile(here/'wasm.js',work/'wasm.js')
    print(run('node','wasm.js',count))
    from overlay import integrated
    counts=integrated(run,work,target,tree)
    sweep=sample(root,work,rerun,k,data)
    report=dict(initial,laser_version=version,base=base,controls=schema,rung3=counts,host=platform.platform(),rustc=run('rustc','--version').strip(),
        rung1=dict(approved=good,residual=total-good,sha256=digest(k)),
        rung2=dict(oracle_tests=harvested,embedded_tests=live_tests,
                   refused=mutations,kmutate=sweep,suite_sha256=digest(k+tests),
                   vectors=len(data.removesuffix('\n').split('\n')),sha256=digest(data),three_arm=all_tests,wasm=count,wasm_suite_sha256=digest(wasm+tests)),
        commands=commands)
    require_unchanged(initial,'design rows')
    assert source()==k and (work/'rows.lsrk').read_text()==k, 'join changed during check'
    assert (work/'suite.lsrk').read_text()==k+tests and committed.read_text()==data
    assert (work/'wasm_suite.lsrk').read_text()==wasm+tests
    encoded=json.dumps(report,indent=2)+'\n'
    (work/'evidence.json').write_text(encoded)
    print('Evidence in',work/'evidence.json')
    # The parent removes this file in its staged group before invoking us.
    # An existing evidence snapshot is immutable in a checkout or archive.
    if not (root/'evidence.json').exists():
        with (root/'evidence.json').open('x') as out: out.write(encoded)

if __name__=='__main__': main()
