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
        parts = ['&mut out_ret'] if '&mut out_ret' in text else []
        parts += [f'&mut crate::observe::Slice(&mut *{name})' for name in re.findall(r'LaserMutSlice \{ ptr: (\w+)\.as_mut_ptr\(\)', text)]
        return (text + f'\n    crate::observe::returned("{function}");'
                + f'\n    crate::observe::answer("{function}", &mut [{", ".join(parts)}]);')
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
    3. With every K return inside one entry (and, for an entry with branch
       labels, inside one branch) replaced by another answer K gave in the
       run, the adapter reacts, and the class of its reaction equals the
       one committed in oracle/dependence.tsv. When that crashes the
       adapter, each of the first four returns that take another answer
       is replaced alone, and the class records whether one of them
       changed the answer. An entry that calls K and
       returns another answer no longer reacts and fails the check."""
    replay = ['./early_replay']
    binaries = [replay] + [list(x) for x in suites]
    env = os.environ.copy()
    env.pop('ORACLE_RETURN', None)
    env.pop('ORACLE_PERTURB', None)
    env['ORACLE_RUST'] = ''
    logs = []
    seconds = []
    import time
    for binary in binaries:
        start = time.monotonic()
        p = subprocess.run(binary, cwd=work, env=env, capture_output=True, text=True, timeout=1800)
        seconds.append(time.monotonic() - start)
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
    # One answer swap per entry, then one per branch label of each entry.
    keys = sorted({key for key, _ in required})
    specs = [(key, None) for key in keys]
    for key in keys:
        labels = sorted({label for e in entered for method, label in e if method == key and label})
        specs += [(key, label) for label in labels]
    def trial(mode, reach):
        """The class of the first decisive run: 'answer' when the vectors
        changed with exit 0 or a suite test failed, 'panic' when every run
        that reacted crashed or stalled, None when nothing reacted."""
        env['ORACLE_PERTURB_MODE'] = mode
        outcome, differs = None, False
        for binary, limit in reach:
            p = run_binary(binary, work, env, limit)
            differs = differs or (p is not None and 'K_SWAP_DIFFERS' in p.stderr)
            if p is None:
                outcome = outcome or ('panic', ' '.join(binary)+': timed out')
            elif binary == replay and not p.returncode and p.stdout != vectors:
                changed = sum(x != y for x, y in zip(p.stdout.splitlines(), vectors.splitlines()))
                return ('answer', f'./early_replay: {changed} answers changed'), differs
            elif p.returncode and binary != replay:
                return ('answer', ' '.join(binary)+': a test failed'), differs
            elif p.returncode:
                outcome = outcome or ('panic', ' '.join(binary)+': exit '+str(p.returncode))
        return outcome, differs
    perturbed = []
    for key, label in specs:
        reach = [(b, max(60, 5 * t)) for b, e, t in zip(binaries, entered, seconds)
                 if any(method == key and (label is None or l == label) for method, l in e)]
        env['ORACLE_PERTURB'] = key if label is None else key+'\t'+label
        outcome, differs = trial('swap', reach)
        if outcome and outcome[0] == 'panic':
            # Every step of a state machine given another input's answer
            # usually crashes it. Replace one return at a time, for the
            # first four that take another answer, and record whether one
            # of them changes the answer.
            for n in range(1, 5):
                env['ORACLE_PERTURB_ONLY'] = str(n)
                one, _ = trial('swap', reach)
                if one is None:
                    break
                if one[0] == 'answer':
                    outcome = ('panic;one:answer', f'return {n}: '+one[1])
                    break
            env.pop('ORACLE_PERTURB_ONLY')
        if outcome:
            result = 'swap:'+outcome[0]
        else:
            # Unchanged under another answer: either K answered one constant
            # (no other answer to give) or the part that differed is never
            # shown. Altered bytes are tried; the class records which.
            kind = 'unseen' if differs else 'constant'
            outcome, _ = trial('alter', reach)
            if not outcome:
                raise SystemExit(f'adapter entry {key} {label or ""} answers the same when K answers differently')
            result = kind+';alter:'+outcome[0]
        perturbed.append(dict(method=key, branch=label or '', result=result, detail=outcome[1]))
    # The committed classes are a ratchet: an entry that answered from
    # another K answer and now does not, as when it returns some other
    # answer after calling K, fails the check.
    observed = {(t['method'], t['branch']): t['result'] for t in perturbed}
    table = 'entry\tbranch\tresult\n' + ''.join(f'{m}\t{b}\t{r}\n' for (m, b), r in sorted(observed.items()))
    (Path(work)/'dependence.tsv').write_text(table)
    committed = Path('oracle/dependence.tsv')
    if not committed.is_file():
        raise SystemExit('no oracle/dependence.tsv; observed:\n'+table)
    expected = {(r[0], r[1]): r[2] for r in (line.split('\t') for line in committed.read_text().splitlines()[1:])}
    if expected != observed:
        diff = sorted(set(expected.items()) ^ set(observed.items()))
        raise SystemExit('adapter dependence differs from oracle/dependence.tsv: '+str(diff))
    env.pop('ORACLE_PERTURB')
    env.pop('ORACLE_PERTURB_MODE')
    print('observed',len(control),'required adapter K returns in',sum(invocations.values()),
          'invocations, each answered by K; caught',len(trials),'same-answer substitutions on every invocation;',
          'refused',len(perturbed),'of',len(specs),'entries and branches when K answered another input,',
          sum(t['result']=='swap:answer' for t in perturbed),'by another answer from K, as oracle/dependence.tsv records')
    return dict(command='./early_replay', suites=[' '.join(x) for x in suites], observed=control,
                invocations=invocations, substitutions=trials,
                perturbed=dict(entries=len(keys), branches=len(specs)-len(keys), refused=len(perturbed), trials=perturbed))
