"""Measure calls from the adapter, separately from direct K replay."""
from pathlib import Path
import os, re, shutil, subprocess

def prepare(root, work, name, early):
    folder = work/'early'
    shutil.copyfile(root/'oracle/observe.rs', folder/'observe.rs')
    with (folder/'lib.rs').open('a') as f:
        f.write('\nmod observe;\n')
    bindings = Path(os.environ['APP_BINDINGS']).read_text()
    # Record only a successful return from the actual extern function.
    pattern = r'(^    let st = unsafe \{ laser_(\w+)\(.*\n    LaserError::from_status\(st\)\?;)'
    bindings, count = re.subn(pattern, r'\1\n    crate::observe::returned("\2");', bindings, flags=re.M)
    if not count:
        raise SystemExit('no instrumentable ABI calls')
    (folder/'observed.rs').write_text(bindings)
    os.environ['APP_BINDINGS'] = str(folder/'observed.rs')
    required = set()
    substitutes = {}
    manifest = {}
    for line in (root/'oracle/calls.tsv').read_text().splitlines():
        key, targets, *replacement = line.split('\t')
        manifest[key] = targets
        if targets != 'host':
            required.update((key, target) for target in targets.split())
        if replacement:
            substitutes[key] = replacement[0]
    # Every K entry the adapter can call must be required of some method, so a
    # Rust body standing in for any of them leaves a required return unseen.
    called = set()
    for path in (root/'oracle/adapter').glob('*.rs'):
        called.update(re.findall(r'\b(?:k|md)::(\w+)\(', path.read_text()))
    unpolicied = called - {target for _, target in required}
    if unpolicied:
        raise SystemExit('adapter K calls without an observation policy '+str(sorted(unpolicied)))
    returns = {}
    for spec in early:
        file, method, value = spec.split('\t')
        key = file+'::'+method
        if key not in manifest:
            raise SystemExit('missing observation policy for '+key)
        returns[key] = value
    # Every method with a policy is observed, including ones that only the
    # unchanged Rust suites reach and so have no early return in early.tsv.
    for key in manifest:
        file, method = key.split('::')
        path = folder/file
        code = path.read_text()
        start = code.index('impl HarnessData {') if name=='harness' and method=='new' else 0
        pos = code.index('{', code.index('fn '+method+'(',start))+1
        hook = f'let _entered = crate::observe::enter("{key}");\n'
        if key in returns:
            hook += f'if std::env::var("ORACLE_RETURN").as_deref()==Ok("{key}") {{ return {returns[key]}; }}\n'
        if key in substitutes:
            hook += f'if std::env::var("ORACLE_RUST").as_deref()==Ok("{key}") {{ {substitutes[key]} }}\n'
        path.write_text(code[:pos]+hook+code[pos:])
    return required, substitutes

def compare(work, vectors, required, substitutes, suites=()):
    """suites: unchanged Rust test binaries linked to the observed adapter.
    Their K returns join the control's, and each must pass."""
    trials = []
    for key in [''] + list(substitutes):
        env = os.environ.copy()
        env.pop('ORACLE_RETURN', None)
        env['ORACLE_RUST'] = key
        p = subprocess.run(['./early_replay'], cwd=work, env=env,
                           capture_output=True, text=True, timeout=120)
        if p.returncode or p.stdout != vectors:
            raise SystemExit('adapter control or Rust substitute changed the answer '+key+'\n'+p.stderr[-1000:])
        hits = set(re.findall(r'^K_RETURN (\S+) (\w+)$', p.stderr, re.M))
        if not key:
            for suite in suites:
                q = subprocess.run(suite, cwd=work, env=env, capture_output=True, text=True, timeout=600)
                if q.returncode:
                    raise SystemExit('observed suite failed '+' '.join(suite)+'\n'+(q.stdout+q.stderr)[-1000:])
                hits |= set(re.findall(r'^K_RETURN (\S+) (\w+)$', q.stderr, re.M))
        missing = required - hits
        if not key:
            if missing:
                raise SystemExit('missing adapter K returns '+str(sorted(missing)))
            control = sorted(required)
        else:
            lost = sorted(fn for method,fn in missing if method == key)
            if not lost:
                raise SystemExit('undetected Rust substitute '+key)
            trials.append(dict(method=key, same_output=True, missing=lost))
    print('observed',len(control),'required adapter K returns and caught',len(trials),'same-answer substitutions')
    return dict(command='./early_replay', suites=[' '.join(x) for x in suites], observed=control, substitutions=trials)
