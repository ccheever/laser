"""Exercise the session producer and the two independent reorder consumers."""
import json, os, re, runpy, shutil, subprocess, sys
from pathlib import Path
import apple_units, overlay, storage, session_providers

root = Path.cwd()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
source = Path(os.environ['RUST_TREE']).resolve()
work = target/'apple-joined'/'native'
work.mkdir(parents=True, exist_ok=True)
tree = work/'exact'
gesture = root/'gestures'
os.environ['TMPDIR'] = str(target/'apple-gestures'/os.environ['K_PIN'])
# Read the group's own adapter and flags. Direct its setup to an independent
# workspace. No file in either the group or the reference checkout is patched.
sys.path.insert(0, str(gesture/'oracle'))
import native
native.tree = tree
native.target = work/'target'
import suite
assert suite.tree == tree
full = native.cargo()
common = full[:full.index('-p')] + ['--features','gestures','-p']
session = common + ['exact-apple-session','--lib']
profiles = [session + ['--test','native'],
            common + ['exact-apple-images','--test','gesture_reorder_abi']]
visitor = 'snapshot_tests::session_snapshot_visit_reorders_syncs_empty_and_populated_scenes'
foreign = 'snapshot_tests::gesture_reorder_sync_reads_only_through_visitor_never_casting_held'
image = 'image_snapshot_reorder_sync_cross_crate_abi_empty_and_populated'
report = dict(compiler=os.environ['K_PIN'], rust_pin=os.environ['EXACT3_PIN'],
              commands=[' '.join(c).replace(str(target),'$CARGO_TARGET_DIR') for c in [full,*profiles]],
              rustflags='--cfg exact_native', joint_adapters=[])

def invalidate():
    # copytree preserves mtimes. The image generator reads sibling Rust
    # sources, so a previously adapted export can look newer than stock.
    packages = ['exact-apple-images','exact-apple-inputs','exact-apple-session','exact-motion']
    if native.target.exists():
        cmd = ['cargo','clean','--offline','--locked','--target-dir',str(native.target)]
        subprocess.run(cmd+[arg for package in packages for arg in ('-p',package)],
                       cwd=tree,check=True)

def check_exports(label):
    # Inspect the generator output, not just the input to its build script.
    outputs = list((native.target/'debug/build').glob('exact-apple-images*/**/out/snapshot.rs'))
    assert outputs, 'missing generated image snapshot'
    for output in outputs:
        code = output.read_text()
        assert ('k::apple_snapshot_apply(' in code)==(label=='adapted'), output
    report[label+'_image_exports'] = len(outputs)

def unfiltered(label, env):
    log = work/(label+'-full.log')
    with log.open('w') as stream:
        status = subprocess.call(full, cwd=tree, env=env, stdout=stream, stderr=subprocess.STDOUT)
    errors = sorted(re.findall(r'^error\[(E\d+)\]: (.*)\n +--> ([^\n]+)', log.read_text(), re.M))
    report[label+'_full'] = dict(exit=status, errors=errors)
    print('Unfiltered', label, 'exit', status, 'diagnostics', len(errors), flush=True)
    return status

def run(label, env, commands):
    log = work/(label+'.log')
    with log.open('w') as stream:
        status = 0
        for command in commands:
            code = subprocess.call(command, cwd=tree, env=env, stdout=stream, stderr=subprocess.STDOUT)
            status = status or code
    result = log.read_text()
    cases = sorted(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$', result, re.M))
    failed = sorted(re.findall(r'^test (\S+) \.\.\. FAILED$', result, re.M))
    report[label] = dict(exit=status, passed=cases, failed=failed)
    print('Joint visitor', label, len(cases), 'passed', failed, flush=True)
    if label.startswith('skip-'):
        assert status and failed == [visitor], result[-1400:]
        return
    if status or failed:
        raise RuntimeError(result[-1800:])
    assert {visitor, foreign, image} <= set(cases)
    assert sum(t.startswith('snapshot_tests::') for t in cases) == 8
    for filename in ['src/snapshot_tests.rs', 'tests/native.rs', 'images/tests/gesture_reorder_abi.rs']:
        assert (tree/'apple'/filename).read_bytes() == (source/'apple'/filename).read_bytes()

def patch(file, anchor, statement):
    path = tree/'apple/src'/file
    text = path.read_text()
    assert text.count(anchor) == 1
    path.write_text(text.replace(anchor, statement+'\n'+anchor))

def stage():
    os.chdir(gesture)
    env = suite.setup()
    os.chdir(root)
    lead = target/'apple-check'
    def invoke(cmd, **kwargs):
        return subprocess.check_output(cmd, cwd=lead, text=True)
    build = tree/'apple/build.rs'
    link = build.read_text()
    overlay.overlay(root, tree, lead, invoke)
    build.write_text(build.read_text().rsplit('}',1)[0]+link.split('{',1)[1])
    runpy.run_path(str(root/'snapshot/oracle/overlay.py'))['install'](
        root/'snapshot', tree, target/'apple-snapshot')
    report['joint_adapters'] = ['lead','snapshot','gestures']
    apple_units.install(root, tree, target, None, report)
    # Skip only one ABI call at a time, leaving original assertions in place.
    patch('snapshot.rs', '        assert!(k::apple_snapshot_visit(',
          '        if std::env::var_os("SKIP_SHOT_VISIT").is_some() { return; }')
    patch('gestures.rs', '    let Ok(n) = usize::try_from(\n        apple_gesture_reorder_sync_snapshot(',
          '    if std::env::var_os("SKIP_GESTURE_SYNC").is_some() { return false; }')
    return env

def catalogues(env):
    # Test the same Rust schema versions as the dependent image consumer.
    shot = target/'apple-snapshot'
    example = tree/'apple/images/examples/apple_catalogues.rs'
    example.parent.mkdir(exist_ok=True)
    example.write_text(f'#[path="{shot}/abi/shot.rs"] mod shot;\n'+
                       (root/'oracle/catalogues.rs').read_text())
    cmd = common + ['exact-apple-images','--example','apple_catalogues']
    cmd[1] = 'run'
    cmd.remove('--no-fail-fast')
    cmd.insert(2,'--quiet')
    # The session build script publishes the snapshot archive to dependents.
    report['commands'].append(' '.join(cmd).replace(str(target),'$CARGO_TARGET_DIR'))
    with (work/'catalogues.log').open('w') as log:
        result = subprocess.check_output(cmd, env=env, cwd=tree, stderr=log, text=True)
    core, images, checks = map(int,result.split())
    assert images>core>=25
    report['revision_loans'] = {'core':core,'images':images}
    report['catalogue_checks'] = checks
    assert report['catalogue_checks']==2*2*102*3

def main():
    if tree.exists(): shutil.rmtree(tree)
    native.prepare()
    env = dict(os.environ, RUSTFLAGS=report['rustflags'], RUSTDOCFLAGS=report['rustflags'])
    invalidate()
    stock = unfiltered('stock', env)
    run('stock', env, profiles)
    check_exports('stock')
    if sys.argv[1:] == ['stock']: return
    env = stage()
    invalidate()
    adapted = unfiltered('adapted', env)
    run('adapted', env, profiles)
    check_exports('adapted')
    assert report['adapted'] == report['stock']
    for fault in ('SHOT_VISIT','GESTURE_SYNC'):
        run('skip-'+fault, dict(env, **{'SKIP_'+fault:'1'}), [session+['--',visitor,'--exact']])
    catalogues(env)
    report['shared_storage'] = storage.check(root, target/'apple-shared'/'storage')
    report['provider_clients']=session_providers.check(work/'provider-clients')
    assert report['stock_full'] == report['adapted_full']
    return bool(stock or adapted)

if __name__ == '__main__':
    try:
        sys.exit(main())
    finally:
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
