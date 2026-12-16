"""Private reference extraction and replay in a disposable build directory."""
from pathlib import Path
import json, os, re, shutil, subprocess, sys
sys.path.insert(0,str(Path.cwd().parent/'oracle'))
os.environ.setdefault('RUST_TREE',str(Path.cwd()))
from group_runner import (evidence, run, finish, repo, work, rust, laser, oracle, wasm_replay,
                          audit, failures, clean)

mode=(sys.argv[1:] or ['all'])[0]
cli=rust/'contract/cli'
integrated=['json_types','files','reader','placed','shapes','typed','providers']
modules=integrated+['permissions']
import readers
import capture
from join import join,reader,reader_files,typed,typed_files

def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in [34,92] else f'\\x{x:02x}' for x in (s.encode() if isinstance(s,str) else s))+'"'

def replay():
    lines=(oracle/'json_types.tsv').read_text().splitlines()
    assert literal(lines[0]) in (work/'json_types.lsrk').read_text()
    tests=['from "json_types.lsrk" import cli_json_holds, cli_is_json']
    for i,line in enumerate(lines[1:]):
        value,result=line.split('\t')
        text=json.loads(value)
        s=literal(text if isinstance(text,str) else '')
        tests.extend([f'pub fn test_cli_json_{i}() -> bool:', '\tfacets no_gc, fuel',
                      f'\treturn cli_is_json({s})=={str(bool(int(result)&1)).lower()} and cli_json_holds({s})=={str(bool(int(result)&2)).lower()}'])
    tests.extend(['pub fn test_cli_json_invalid() -> bool:', '\tfacets no_gc, fuel',
                  r'	return not cli_is_json(b"json<\xff>") and not cli_json_holds(b"enum<\xff>")'])
    (work/'json_types_test.lsrk').write_text('\n'.join(tests)+'\n')

    code=(oracle/'permissions_test.in').read_text()
    vectors=(oracle/'permissions.tsv').read_text()+(oracle/'permissions_raw.tsv').read_text()
    for i,line in enumerate(vectors.splitlines()):
        src,expected=line.split('\t')
        code+=f'\npub fn test_cli_perm_{i}() -> bool:\n\tfacets fuel\n\treturn cli_perm_replay(src: {literal(src)}, expected: {literal(json.loads(expected))})\n'
    (work/'permissions_test.lsrk').write_text(code)

    capture.replay(literal)
    readers.replay(literal)
    from projection import replay as project
    project(literal,oracle,work)

def build():
    for path in [repo.parent/'shared.lsrk',repo.parent/'paths/workspace_policy.lsrk']:
        shutil.copyfile(path,work/path.name)
    for path in (repo.parent/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(path,work/path.name)
    shutil.copyfile(repo/'frames.lsrk',work/'frames.lsrk')
    for name in modules:
        file=name+'.lsrk'
        if name=='typed':
            (work/file).write_text(typed(repo))
        elif name=='shapes':
            (work/file).write_text(reader(repo,['declaration','shapes']))
        elif name=='reader':
            (work/file).write_text(reader(repo))
        elif name=='permissions':
            (work/file).write_text(join(repo,['store','permissions']))
        else:
            shutil.copyfile(repo/file,work/file)
        log=run(1,'build_'+name,[laser,'build',file,'--release','--lean','--symbol-prefix','cli_packages_'+name+'_',
                             '--emit-abi','abi','--static-lib','lib'+name+'.a'])
        step=evidence['rungs']['1'][-1]
        if 'approved' not in step:
            approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',log).groups())
            step.update(approved=approved,residual=total-approved)

def reference():
    log=run(2,'cargo',['cargo','build','--offline','--locked','-p','contract','--lib',
                       '--message-format=json'],cwd=rust,CARGO_TARGET_DIR=str(work/'reference'),CARGO_PROFILE_DEV_DEBUG='0')
    files=[Path(f) for line in log.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['--edition=2024','-O','answers.rs','-o','answers','-Lnative=.']
    for name in modules:
        args.append('-lstatic='+name)
    for name in ['serde_json','contract']:
        f=next(p for p in files if re.fullmatch('lib'+name+r'(-[a-f0-9]+)?\.rlib',p.name))
        args+=['--extern',name+'='+str(f)]
    for p in sorted({p.parent for p in files}):
        args+=['-L','dependency='+str(p)]
    (work/'args').write_text('\n'.join(args)+'\n')
    capture.answers(files,mode)
    shutil.copyfile(cli/'src/declaration/json.rs',work/'json.rs')
    shutil.copyfile(oracle/'answers.rs',work/'answers.rs')
    shutil.copyfile(cli/'src/declaration/permissions.rs',work/'permissions_ref.rs')
    shutil.copyfile(oracle/'permissions.rs',work/'permissions.rs')
    readers.answers(files,mode)
    run(2,'compile_answers',['rustc','@args'])
    output=run(2,'answers',['./answers','vectors'])
    if mode!='harvest': assert output==(oracle/'json_types.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(output.splitlines())-1

    output=run(2,'permissions',['./answers','permissions'])
    if mode!='harvest': assert output==(oracle/'permissions.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(output.splitlines())

    output=run(2,'raw_permissions',['./answers','raw_permissions'])
    if mode!='harvest': assert output==(oracle/'permissions_raw.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(output.splitlines())

def bench():
    rows=[]
    for i in range(5):
        row={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            fields=run(2,arm+str(i),['python3','-c',
                'import subprocess,resource,sys; print(subprocess.check_output(sys.argv[1:]).decode().strip(), resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)',
                './answers',arm]).split()
            count,ns,rss=map(int,fields)
            row[arm]=dict(checksum=count,ns=ns,ru_maxrss=rss)
        assert row['rust']['checksum']==row['k']['checksum']>0
        print(row)
        rows.append(row)
    (repo/'baseline.json').write_text(json.dumps(rows,indent=2)+'\n')

def main():
    evidence['rustc']=run(1,'rustc',['rustc','--version']).strip()
    version=run(1,'laser',[laser,'--version']).strip()
    assert evidence['compiler_pin'] in version
    build()
    if mode!='all' or os.environ.get('CLI_SCHEDULE_AUDIT'):
        comparisons()
        if mode=='all':
            from suites import suites
            suites(integrated)
        return
    report=work/'integration.json'
    report.unlink(missing_ok=True)
    job=subprocess.Popen([sys.executable,'-B',oracle/'integration.py',*integrated])
    try:
        comparisons()
    finally:
        rc=job.wait()
        results=json.loads(report.read_text())
        assert all(results[k]==evidence[k] for k in ('compiler_pin','exact3_pin'))
        evidence['rungs']['3']=results['rungs']['3']
        failures.extend(results['failed_steps'])
        for key in ('placed_bindings_by_case','bindings_by_case','new_failures','removed_failures',
                    'rung3_passed','stock_equivalent'):
            if key in results: evidence[key]=results[key]
        if rc or 'stock_equivalent' not in results: failures.append('integration incomplete')

def comparisons():
    if mode!='k':
        reference()
        if mode=='bench': return bench()
        from generate_setup import prepare,measure
        prepare(cli/'src',work,oracle)
        measure(work)
        run(2,'compile_generated',['rustc','@stress.args'])
        output=run(2,'signature',['./generate','signature'])
        if mode=='harvest': return
        assert output==(oracle/'signature.tsv').read_text()
        evidence['rungs']['2'][-1]['vectors']=len(output.splitlines())
        from probe import controls
        controls(integrated)
        n=run(2,'generated',['./answers','generate'])
        assert int(n)==100000
        evidence['rungs']['2'][-1]['generated']=int(n)
        count=1000000 if mode in ('diff','all') else 512
        points=work/'package.seeds'
        points.unlink(missing_ok=True)
        output=run(2,'grammar',['./generate',str(count)],CLI_PACKAGE_CHECKPOINTS=str(points))
        assert points.stat().st_size==16*count
        import hashlib
        evidence['rungs']['2'][-1]['checkpoints_sha256']=hashlib.sha256(points.read_bytes()).hexdigest()
        boundary,generated,report=output.splitlines()
        calls=json.loads(report)
        assert calls and all(n>=count for n in calls.values()),calls
        evidence['rungs']['2'][-1]['calls']=calls
        assert int(generated)==count and boundary.startswith('transport ')
        evidence['rungs']['2'][-1].update(seed=1133011,generated=int(generated),transport=int(boundary.split()[1]))
    replay()
    for module in modules:
        file=module+'_test.lsrk'
        names=re.findall(r'^pub fn (test_cli_\w+)\(', (work/file).read_text(), re.M)
        report=json.loads(run(2,'test_'+module,[laser,'test',file,'--json']))
        assert report['test_report_version']==2 and report['ok'] and not report['entry_errors']
        assert report['arms']==['native-o3','native-asan-ubsan','pilot']
        entry,=report['entries']
        assert entry['path']==file and entry['status']=='complete'
        assert entry['tests']==[dict(name=n,status='passed') for n in names]
        assert report['passed']==len(names)>0
        evidence['rungs']['2'][-1].update(passed=len(names),tests=len(names),arms=report['arms'])
    wasm_replay('pkg_wasm',[m for m in modules if m not in ('reader','shapes','typed')])
    wasm_replay('pkg_reader',['reader'])
    wasm_replay('pkg_shapes',['shapes'])
    wasm_replay('pkg_typed',['typed'])
    if mode in ('all','diff'):
        from audit_gate import before_audit
        before_audit()
        from audit import sample
        sample('typed',typed_files,12)
        sample('shapes',['shapes'],20)
        sample('providers',['providers'],24)
        sample('placed',['placed'],20)
        sample('reader',reader_files)
        sample('files',['files'],16)
        sample('permissions',['store','permissions'],40)
        sample('json_types',['json_types'],40)

if mode in ('all','diff'): finish(main)
elif mode in ('k','bench','harvest','quick'): main()
else: raise SystemExit('usage: ./check.sh [k|bench|harvest|quick|diff]')
