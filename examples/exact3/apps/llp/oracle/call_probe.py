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
    for spec in early:
        file, method, value = spec.split('\t')
        key = file+'::'+method
        if key not in manifest:
            raise SystemExit('missing observation policy for '+key)
        path = folder/file
        code = path.read_text()
        start = code.index('impl HarnessData {') if name=='harness' and method=='new' else 0
        pos = code.index('{', code.index('fn '+method+'(',start))+1
        hook = f'let _entered = crate::observe::enter("{key}");\n'
        hook += f'if std::env::var("ORACLE_RETURN").as_deref()==Ok("{key}") {{ return {value}; }}\n'
        if key in substitutes:
            hook += f'if std::env::var("ORACLE_RUST").as_deref()==Ok("{key}") {{ {substitutes[key]} }}\n'
        path.write_text(code[:pos]+hook+code[pos:])
    return required, substitutes

def compare(work, vectors, required, substitutes):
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
    return dict(command='./early_replay', observed=control, substitutions=trials)
