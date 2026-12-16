"""Run from the crate directory. All generated inputs and builds stay in scratch."""
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from test_reports import checked
import group_stage, fields, build, overlay, fixtures, integration, suite, recheck, runpy, apple_units, samples

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
tree = work / 'exact'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
record = {'host': platform.platform(), 'compiler': os.environ['K_PIN'],
          'rust_pin': os.environ['EXACT3_PIN'], 'commands': []}

def run(args, cwd=work, fail=False, rung=0):
    args = list(map(str, args))
    env = os.environ.copy()
    if args[:2]==[laser,'test']: args+=['--native-timeout-ms','3600000']
    if args[0] == laser and sys.platform == 'darwin' and args[1] == 'test':
        env['CCC_OVERRIDE_OPTIONS'] = 'x-fuse-ld=lld'
        record['test_linker'] = 'Apple ld via CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld'
    p = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = p.stdout
    cmd = ' '.join(args).replace(laser, '$LASER').replace(str(work), '$TMPDIR').replace(str(root), '.').replace(os.environ['CARGO_TARGET_DIR'], '$CARGO_TARGET_DIR')
    row = {'command': cmd, 'rung': rung, 'exit': p.returncode}
    record['commands'].append(row)
    print(cmd, p.returncode, flush=True)
    if fail is not None and (p.returncode == 0) == fail:
        print(log[-4500:])
        raise RuntimeError(cmd)
    if args[:2]==[laser,'test']:
        assert p.returncode in (0,1)
        return json.dumps(checked(p.stdout, [args[2]], fail))
    return log

def prepare():
    source = Path(os.environ['RUST_TREE']).resolve()
    if not (tree / '.ready').exists():
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(source, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
        (tree / '.ready').write_text(record['rust_pin'])
    assert (tree / '.ready').read_text() == record['rust_pin']
    restore()
    examples = tree/'apple/examples'
    examples.mkdir(exist_ok=True)
    fixtures.install(tree/"apple",root/"oracle/adapter")
    name=examples/'apple_vectors.rs'
    if not name.exists() or (root/'oracle/vectors.rs').read_bytes() != name.read_bytes():
        shutil.copyfile(root/'oracle/vectors.rs', name)

def restore():
    source=Path(os.environ['RUST_TREE']).resolve()
    assert not (source/'apple/build.rs').exists()
    # An interrupted snapshot replay can leave a gestures-only example
    # in this shared scratch workspace. Cargo auto-discovers it by default.
    for file in ('shot_vectors.rs','projection.inc','snapshot_cases.inc','shot_offsets.rs','shot_document.inc','shot_native.rs','apple_generate.rs'):
        if not (source/'apple/examples'/file).exists():
            (tree/'apple/examples'/file).unlink(missing_ok=True)
    apple_units.restore(source,root,tree)
    (tree/'apple/build.rs').unlink(missing_ok=True)
    for name in ['src/lib.rs','src/links.rs','src/revision.rs','src/accessibility.rs','src/identifiers.rs','link_table.rs','src/snapshot.rs','src/observation.rs']:
        if (source/'apple'/name).read_bytes() != (tree/'apple'/name).read_bytes():
            shutil.copyfile(source/'apple'/name, tree/'apple'/name)
def oracle():
    prepare()
    run(['cargo','build','--locked','--offline','-p','exact-apple-session','--example','apple_vectors'], tree)
    data = run([Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_vectors'],tree)
    path = root/'oracle/vectors.txt'
    if mode == 'refresh':
        path.write_text(data)
    expected=path.read_text()
    if sys.platform!='darwin':
        # Only settings installation is cfg-gated, and is last in both traces.
        def local(row):
            if row[0]=='select':
                row[3]=False
                if row[1]==4: row[4]=row[2]
            return row
        expected=''.join(json.dumps(local(json.loads(line)),separators=(',',':'),ensure_ascii=False)+'\n'
                         for line in expected.splitlines())
        record['not_run']=['macOS swift_reader','Apple settings install']
    if data != expected:
        raise RuntimeError('Rust vectors differ from the committed vectors')
    return data

def bench():
    prepare()
    # Cargo reports artifacts even for a warm build. Its library layout is toolchain-specific.
    p = subprocess.run(['cargo','build','--release','--offline','--locked','-p',
                        'exact-apple-session','--lib','--message-format=json'],cwd=tree,
                       stdout=subprocess.PIPE,text=True,check=True)
    artifacts = [json.loads(line) for line in p.stdout.splitlines()]
    dirs = set()
    for row in artifacts:
        if row['reason']!='compiler-artifact': continue
        for name in row['filenames']:
            if name.endswith(('.rlib','.so','.dylib')):
                dirs.add(str(Path(name).parent))
                if row['target']['name']=='exact_apple_session':
                    lib=name
    args = ['rustc','--edition=2021','-Cpanic=abort','-Clto=thin','-O',root/'oracle/bench.rs','-o',work/'bench',
            '--extern','exact_apple_session='+lib,'-L','native='+str(work)]
    for directory in sorted(dirs):
        args.extend(['-L','dependency='+directory])
    subprocess.run(args,cwd=work,check=True)
    subprocess.run([work/'bench'],cwd=work,check=True)

def providers():
    snapshots=sorted((root.parent/'base/snapshot').glob('[0-9][0-9][0-9]'))
    count=0
    for file in sorted((root/'vendor').rglob('*')):
        if not file.is_file(): continue
        path=file.relative_to(root/'vendor')
        if path.parts[0]=='base':
            upstream=snapshots[-1]/path.relative_to('base')
            print(path, 'snapshot', snapshots[-1].name)
            record['base_snapshot']=snapshots[-1].name
        else:
            upstream=root.parent/path
        if file.read_bytes()!=upstream.read_bytes():
            raise RuntimeError(f'vendored provider changed: {path}')
        count+=1
    record['unmodified_providers']=count

def main():
    if mode=='mutate':
        return subprocess.run([sys.executable,'-B','oracle/mutate.py',*sys.argv[2:]],check=True)
    assert mode in ('check','differential','build','bench','refresh')
    providers()
    build.build(root,work,laser,run,record,owner_abi=mode!='build')
    if mode=='build':
        print(record)
        return
    if mode=='bench': return bench()
    record['rustc']=run(['rustc','--version']).strip()
    record['verified_local_sweeps']={n:h for n in samples.names if (h:=samples.lookup(n,root,work))}
    data=oracle()
    record['diagnostic_vectors']=fields.harvest(root,tree,work,run,mode=='refresh')
    suite.execute(root,work,laser,run,record,data)
    recheck.run_seeds(work,laser,run,record)
    integration.generated(root,tree,work,run,record,data)
    full=mode=='check'
    if full:
        stock=integration.tests(tree,work,run,record,'stock')
    # Exercise the same snapshot archive with the lead shim in one Rust image.
    run(['bash','./check.sh','build'],group_stage.project(root,work,'snapshot'),rung=1)
    shot=Path(os.environ['CARGO_TARGET_DIR'])/'apple-snapshot'
    run(['cargo','clean','--offline','--locked','-p','exact-apple-session'],tree)
    try:
        overlay.overlay(root,tree,work,run)
        runpy.run_path(str(root/'snapshot/oracle/overlay.py'))['install'](root/'snapshot',tree,shot)
        record['joint_adapters']=['lead','snapshot']
        apple_units.install(root,tree,Path(os.environ['CARGO_TARGET_DIR']),run,record)
        integration.instrument(work)
        integration.audit(tree,work,run,record,data)
        record['differential']='passed'
        if full:
            adapted=integration.tests(tree,work,run,record,'adapted')
            record['rung3']=bool(stock and adapted)
    finally:
        restore()
    if full:
        (root/'evidence.json').write_text(json.dumps(record,indent=2)+'\n')
        if not record['rung3']: sys.exit(1)
    else:
        (work/'differential.json').write_text(json.dumps(record,indent=2)+'\n')

if __name__=='__main__':
    main()
