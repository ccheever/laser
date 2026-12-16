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
    def instrument(m):
        text, function = m.group(1), m.group(2)
        hook = f'\n    crate::observe::returned("{function}");\n    if crate::observe::perturbed("{function}") {{'
        if '&mut out_ret' in text:
            hook += ' crate::observe::Perturb::perturb(&mut out_ret);'
        for name in re.findall(r'LaserMutSlice \{ ptr: (\w+)\.as_mut_ptr\(\)', text):
            hook += f' crate::observe::Perturb::perturb(&mut *{name});'
        return text + hook + ' }'
    bindings, count = re.subn(pattern, instrument, bindings, flags=re.M)
    if not count:
        raise SystemExit('no instrumentable ABI calls')
    (folder/'observed.rs').write_text(bindings)
    os.environ['APP_BINDINGS'] = str(folder/'observed.rs')
    required = set()
    substitutes = {}
    manifest = {}
    labels = {}
    for line in (root/'oracle/calls.tsv').read_text().splitlines():
        key, targets, *rest = line.split('\t')
        manifest[key] = targets
        if targets != 'host':
            required.update((key, target) for target in targets.split())
        if rest and rest[0]:
            substitutes[key] = rest[0]
        if len(rest) > 1:
            labels[key] = rest[1]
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
        names = '' if manifest[key] == 'host' else ', '.join(f'"{t}"' for t in manifest[key].split())
        label = labels.get(key, 'String::new()')
        hook = f'let _entered = crate::observe::enter("{key}", &[{names}], {label});\n'
        if key in returns:
            hook += f'if std::env::var("ORACLE_RETURN").as_deref()==Ok("{key}") {{ return {returns[key]}; }}\n'
        if key in substitutes:
            hook += f'if std::env::var("ORACLE_RUST").as_deref()==Ok("{key}") {{ {substitutes[key]} }}\n'
        path.write_text(code[:pos]+hook+code[pos:])
    return required, substitutes

def limited():
    import resource
    resource.setrlimit(resource.RLIMIT_AS, (4 << 30, 4 << 30))

def run_binary(command, work, env, timeout):
    try:
        return subprocess.run(command, cwd=work, env=env, capture_output=True, text=True,
                              timeout=timeout, preexec_fn=limited)
    except subprocess.TimeoutExpired:
        return None

def compare(work, vectors, required, substitutes, suites=()):
    """suites: unchanged Rust test binaries linked to the observed adapter.
    Their K returns join the control's, and each must pass.

    Three rules hold, for every entry in calls.tsv (R9).
    1. In the control, every invocation of an entry sees a return from one of
       its own K functions (no K_MISSING line), so a branch answered without
       K fails the check for the input that reaches it.
    2. With a Rust substitute active, the answers stay equal and every
       invocation of that entry is reported missing, by branch label.
    3. With K's results altered inside one entry (and, for an entry with
       branch labels, inside one branch), the adapter's answer or exit
       changes, so an entry that calls K and returns another answer fails."""
    replay = ['./early_replay']
    binaries = [replay] + [list(x) for x in suites]
    env = os.environ.copy()
    env.pop('ORACLE_RETURN', None)
    env.pop('ORACLE_PERTURB', None)
    env['ORACLE_RUST'] = ''
    logs = []
    for binary in binaries:
        p = subprocess.run(binary, cwd=work, env=env, capture_output=True, text=True, timeout=1800)
        if p.returncode or (binary == replay and p.stdout != vectors):
            raise SystemExit('observed control failed '+' '.join(binary)+'\n'+(p.stdout+p.stderr)[-1000:])
        logs.append(p.stderr)
    hits = set(re.findall(r'^K_RETURN (\S+) (\w+)$', '\n'.join(logs), re.M))
    unanswered = re.findall(r'^K_MISSING (\S+) ?(.*)$', '\n'.join(logs), re.M)
    missing = required - hits
    if missing:
        raise SystemExit('missing adapter K returns '+str(sorted(missing)))
    if unanswered:
        raise SystemExit('adapter invocations answered without K '+str(sorted(set(unanswered))[:20]))
    control = sorted(required)
    entered = [re.findall(r'^K_ENTER (\S+) ?(.*)$', log, re.M) for log in logs]
    invocations = {}
    for method, _ in entered[0] + [x for e in entered[1:] for x in e]:
        invocations[method] = invocations.get(method, 0) + 1
    trials = []
    for key in substitutes:
        env['ORACLE_RUST'] = key
        p = subprocess.run(replay, cwd=work, env=env, capture_output=True, text=True, timeout=600)
        if p.returncode or p.stdout != vectors:
            raise SystemExit('Rust substitute changed the answer '+key+'\n'+p.stderr[-1000:])
        calls = [label for method, label in re.findall(r'^K_ENTER (\S+) ?(.*)$', p.stderr, re.M) if method == key]
        caught = [label for method, label in re.findall(r'^K_MISSING (\S+) ?(.*)$', p.stderr, re.M) if method == key]
        if not calls or len(caught) != len(calls):
            raise SystemExit(f'undetected Rust substitute {key}: {len(caught)} of {len(calls)} invocations caught')
        trials.append(dict(method=key, same_output=True, invocations=len(calls),
                           caught=len(caught), branches=sorted(set(caught))))
    env['ORACLE_RUST'] = ''
    # One perturbation per entry, then one per branch label of each entry.
    keys = sorted({key for key, _ in required})
    specs = [(key, None) for key in keys]
    for key in keys:
        labels = sorted({label for e in entered for method, label in e if method == key and label})
        specs += [(key, label) for label in labels]
    perturbed = []
    for key, label in specs:
        reach = [b for b, e in zip(binaries, entered)
                 if any(method == key and (label is None or l == label) for method, l in e)]
        env['ORACLE_PERTURB'] = key if label is None else key+'\t'+label
        outcome = None
        for binary in reach:
            p = run_binary(binary, work, env, 900)
            if p is None:
                outcome = ' '.join(binary)+': timed out'
            elif p.returncode:
                outcome = ' '.join(binary)+': exit '+str(p.returncode)
            elif binary == replay and p.stdout != vectors:
                outcome = ' '.join(binary)+': answers changed'
            if outcome:
                break
        if not outcome:
            raise SystemExit(f'adapter entry {key} {label or ""} answers the same when K answers differently')
        perturbed.append(dict(method=key, branch=label, refused_by=outcome))
    env.pop('ORACLE_PERTURB')
    print('observed',len(control),'required adapter K returns in',sum(invocations.values()),
          'invocations, each answered by K; caught',len(trials),'same-answer substitutions on every invocation;',
          'refused',len(perturbed),'of',len(specs),'entries and branches with K results altered')
    return dict(command='./early_replay', suites=[' '.join(x) for x in suites], observed=control,
                invocations=invocations, substitutions=trials,
                perturbed=dict(entries=len(keys), branches=len(specs)-len(keys), refused=len(perturbed), trials=perturbed))
