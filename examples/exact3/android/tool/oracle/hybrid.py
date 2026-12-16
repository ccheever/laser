"""Compare verify_hybrid_with on generated APKs: unmodified Rust against the overlay.

Both copies get the same appended test module (oracle/hybrid_cases.rs); the
function under test is the original text in one and the K walk in the other.
"""
from pathlib import Path
import os, shutil, subprocess

CASES = Path('oracle/hybrid_cases.rs')

def run_cases(root, out, count, extra={}, test='generated_hybrid_cases', env=('AT_HYBRID_OUT','AT_HYBRID_CASES')):
    tests = root/'android/tool/src/hybrid_verify_tests.rs'
    text = tests.read_text()
    if 'mod generated_cases' not in text:
        tests.write_text(text+'\n'+CASES.read_text())
    out.unlink(missing_ok=True)
    proc = subprocess.run(['cargo','test','--offline','--locked','-p','exact-android-tool','--lib','--',
        'hybrid_verify_tests::generated_cases::'+test,'--exact','--test-threads=1'],
        cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        env=dict(os.environ, **{env[0]: str(out), env[1]: str(count)}, **extra))
    assert proc.returncode == 0 and '1 passed' in proc.stdout, proc.stdout[-4000:]
    return out

def reference(tree, work, count):
    root = work/'hybrid_reference'
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(tree, root, symlinks=True, ignore=shutil.ignore_patterns('.git','target','node_modules'))
    # The reference also writes the K walk vectors (AT_HYBRID_VEC).
    return run_cases(root, work/'hybrid_reference.txt', count, {'AT_HYBRID_VEC': str(work/'hybrid_walk.txt')})

def compare(tree, work, staged, count, extra={}):
    """Stream both result files; report every difference count and the first ones."""
    want = reference(tree, work, count)
    got = run_cases(staged, work/'hybrid_overlay.txt', count, extra)
    n = differ = panics = 0
    first = []
    kinds = {}
    distinct = set()
    with want.open() as a, got.open() as b:
        for x, y in zip(a, b):
            n += 1
            outcome = x.rstrip('\n').split(' ', 1)[1]
            kinds[outcome.split(' ', 1)[0]] = kinds.get(outcome.split(' ', 1)[0], 0)+1
            distinct.add(outcome[:200])
            panics += y.rstrip('\n').endswith(' panic')
            if x != y:
                differ += 1
                if len(first) < 5: first.append((x.rstrip('\n'), y.rstrip('\n')))
        assert a.readline() == b.readline() == ''
    assert n == count, (n, count)
    return dict(cases=count, differ=differ, first=first, outcomes=kinds, distinct_results=len(distinct), overlay_panics=panics)

def controls(work, staged, count, names=('at_hybrid_stage1','at_hybrid_walk','at_hybrid_after','at_hybrid_overhead')):
    """R9: each K entry of the walk, skipped or poisoned, must change some result."""
    want = (work/'hybrid_reference.txt').open().readlines()[:count]
    caught = {}
    for name in names:
        for extra in ({}, {'AT_POISON':'1'}):
            out = run_cases(staged, work/'hybrid_control.txt', count, dict(extra, AT_SKIP=name))
            got = out.open().readlines()
            changed = sum(a != b for a, b in zip(want, got))
            key = name+('/poison' if extra else '')
            caught[key] = changed
            assert changed, ('K entry skipped without a difference', key)
    return caught

def check(tree, work, staged, count, control_count=20000):
    result = compare(tree, work, staged, count)
    assert result['differ'] == 0 and result['overlay_panics'] == 0, result
    result['skip_controls'] = controls(work, staged, min(count, control_count))
    return result

def paired(work, staged, count, test, env, names, control_count=20000):
    """One generated test in the Rust copy (after reference()) and the overlay; each K name skipped or poisoned must change results."""
    run = lambda root, out, n, extra={}: run_cases(root, out, n, extra, test, env)
    want = run(work/'hybrid_reference', work/(test+'_reference.txt'), count)
    got = run(staged, work/(test+'_overlay.txt'), count)
    n = differ = panics = 0
    first, kinds, distinct = [], {}, set()
    with want.open() as a, got.open() as b:
        for x, y in zip(a, b):
            n += 1
            outcome = x.rstrip('\n').split(' ', 1)[1]
            kinds[outcome.split(' ', 1)[0]] = kinds.get(outcome.split(' ', 1)[0], 0)+1
            distinct.add(outcome[:200])
            # A result field is exactly `panic` (Debug text is quoted).
            panics += 'panic' in y.rstrip('\n').split(' ', 1)[1].split(' | ')
            if x != y:
                differ += 1
                if len(first) < 5: first.append((x.rstrip('\n'), y.rstrip('\n')))
        assert a.readline() == b.readline() == ''
    assert n == count, (n, count)
    result = dict(cases=count, differ=differ, first=first, distinct_results=len(distinct), overlay_panics=panics)
    if len(kinds) < 20: result['outcomes'] = kinds
    assert differ == 0 and panics == 0, result
    reference = want.open().readlines()[:control_count]
    result['skip_controls'] = {}
    for name in names:
        for extra in ({}, {'AT_POISON': '1'}):
            out = run(staged, work/(test+'_control.txt'), min(count, control_count), dict(extra, AT_SKIP=name))
            changed = sum(x != y for x, y in zip(reference, out.open().readlines()))
            key = name+('/poison' if extra else '')
            result['skip_controls'][key] = changed
            assert changed, ('K entry skipped without a difference', key)
    return result

def expectations(work, staged, count):
    """resolve_expectations on generated app directories and flags."""
    return paired(work, staged, count, 'generated_expectations', ('AT_EXPECT_OUT','AT_EXPECT_CASES'), ['at_hybrid_expect'])

def helpers(work, staged, count):
    """map_world_crate, check_surface_world_isolation, check_platform_needed and check_cleartext."""
    return paired(work, staged, count, 'generated_helpers', ('AT_HELPER_OUT','AT_HELPER_CASES'),
                  ['at_world_crate', 'at_hybrid_isolation', 'at_hybrid_needed', 'at_hybrid_plain'])

BAKE = Path('oracle/hybrid_bake.rs')

def bake(work, staged, count):
    """LiveTools' bake_shaders package: K against unmodified Rust's table lookup, in the overlay."""
    src = staged/'android/tool/src/hybrid_verify.rs'
    text = src.read_text()
    if 'mod generated_bake' not in text:
        src.write_text(text+'\n'+BAKE.read_text())
    def run(extra):
        out = work/'hybrid_bake.txt'
        out.unlink(missing_ok=True)
        proc = subprocess.run(['cargo','test','--offline','--locked','-p','exact-android-tool','--lib','--',
            'hybrid_verify::generated_bake::generated_bake','--exact','--test-threads=1'],
            cwd=staged, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            env=dict(os.environ, AT_BAKE_OUT=str(out), AT_BAKE_CASES=str(count), **extra))
        assert proc.returncode == 0 and '1 passed' in proc.stdout, proc.stdout[-4000:]
        head, *first = out.read_text().split('\n')
        cases, differ, baked, other = map(int, head.split())
        return dict(cases=cases, differ=differ, baked=baked, other=other, first=[f for f in first if f])
    result = run({})
    assert result['differ'] == 0 and result['baked'] and result['other'], result
    result['skip_controls'] = {}
    for extra in ({}, {'AT_POISON': '1'}):
        changed = run(dict(extra, AT_SKIP='at_hybrid_bake'))['differ']
        key = 'at_hybrid_bake'+('/poison' if extra else '')
        result['skip_controls'][key] = changed
        assert changed, ('K entry skipped without a difference', key)
    return result

VEC = Path('oracle/hybrid_walk.vec')
# Rust texts the walk decides (verify_hybrid_with up to the DEX numbering and
# the callees it makes there). A misfiled text can only make a K vector fail.
WALK = ['hybrid APK ZIP directory is malformed', 'hybrid APK ZIP data descriptors', 'hybrid APK signature block',
    'duplicate hybrid APK entry ', 'resources.arsc must be', 'ExactResources.json must be uncompressed',
    'unsupported Android APK resource ', r'(?s).+ must be stored uncompressed', r'(?s).+ is empty( \(violates P9\))?$',
    r'assets/ExactModules\.json must be nonempty', 'release hybrid APK carries', 'native library must be an ELF64',
    'native library has no PT_LOAD', 'PT_LOAD #', 'non-world APK leaked (lib/|assets/world)', r'(?s).+ contains raw WGSL marker',
    'unexpected shader bundle entry', 'unexpected asset bundle entry', 'bundled (image|video|font) asset', 'unexpected hybrid APK entry',
    'hybrid APK has more than 16', 'required hybrid APK entries are missing', 'hybrid APK DEX entries must be canonical']

def classify(answer):
    import re
    if answer[0] == 'ok':
        import struct
        return 3, struct.pack('<9Q', *map(int, answer[1:10]))
    assert answer[0] == 'err', answer
    text = bytes.fromhex(answer[1]).decode()
    if text.startswith('assets/app.ibc verification failed'): return 4, b''
    if text.startswith('assets/font-stacks.json is not valid JSON') or text == 'assets/font-stacks.json must be a JSON object': return 5, b''
    if any(re.match(p, text) for p in WALK): return 1, text.encode()
    return 2, b''

def harvest(work):
    """Write the walk vectors from the reference run (oracle/hybrid_cases.rs, AT_HYBRID_VEC)."""
    rows = []
    for line in (work/'hybrid_walk.txt').read_text().splitlines():
        n, apk, world, clear, start, end, count, *answer = line.split(' ')
        kind, want = classify(answer)
        if start == '-': start, end, count = '0', '0', str(0xffffffff)
        rows.append(' '.join([n, apk, world, clear, start, end, count, str(kind), want.hex() or '-']))
    return '\n'.join(rows)+'\n'

def replay(literal):
    for line in VEC.read_text().splitlines():
        n, apk, world, clear, start, end, count, kind, want = line.split(' ')
        w = b'' if world == '-' else bytes.fromhex(world)
        yield ('pub fn test_walk_%s() -> bool:\n\treturn tv_walk(apk: %s,start: %s,end: %s,count: %s,world: %s,has_world: %s,cleartext: %s,kind: %s,want: %s)\n'
            % (n, literal(bytes.fromhex(apk)), start, end, count, literal(w), 'true' if world != '-' else 'false',
               'true' if clear == '1' else 'false', kind, literal(b'' if want == '-' else bytes.fromhex(want))))

AFTER = Path('oracle/hybrid_after.vec')

def rust_str(debug):
    """Undo Rust's Debug of a str (the reference file writes `err {e:?}`)."""
    assert debug[0] == debug[-1] == '"', debug
    out, i, s = [], 1, debug[:-1]
    while i < len(s):
        c = s[i]
        if c != '\\':
            out.append(c); i += 1; continue
        e = s[i+1]
        if e == 'u':
            j = s.index('}', i)
            out.append(chr(int(s[i+3:j], 16))); i = j+1; continue
        out.append({'n': '\n', 'r': '\r', 't': '\t', '0': '\0', '\\': '\\', '"': '"', "'": "'"}[e]); i += 2
    return ''.join(out)

def picks(work, limit=200_000, per_shape=1):
    """Cases to record for the after vectors: the first of each outcome shape, twelve of an accepted one."""
    import re
    seen, chosen = {}, []
    with (work/'hybrid_reference.txt').open() as f:
        for line in f:
            n, outcome = line.rstrip('\n').split(' ', 1)
            if int(n) >= limit: break
            shape = re.sub(r'[0-9]+', 'N', outcome)[:72] if outcome.startswith('err') else re.sub(r'[1-9][0-9]*', 'N', outcome)
            if seen.get(shape, 0) < (12 if outcome.startswith('ok') else per_shape):
                seen[shape] = seen.get(shape, 0)+1
                chosen.append(n)
    return chosen

def transcripts(work, staged):
    """Record the chosen cases' at_hybrid_after calls in the overlay."""
    pick = work/'hybrid_pick.txt'
    pick.write_text(' '.join(picks(work))+'\n')
    out = work/'hybrid_transcript.txt'
    out.unlink(missing_ok=True)
    run_cases(staged, work/'hybrid_picked.txt', 200_000, {'AT_HYBRID_PICK': str(pick), 'AT_HYBRID_TRANSCRIPT_OUT': str(out)})
    return out

def harvest_after(work):
    import re, struct
    reference = {}
    with (work/'hybrid_reference.txt').open() as f:
        for line in f:
            n, outcome = line.rstrip('\n').split(' ', 1)
            if int(n) >= 200_000: break
            reference[n] = outcome
    rows, case = [], None
    def flush():
        if case and case[1]:
            head, calls = case
            n = head[0]
            last = calls[-1]
            status, q = int(last[8]), int(last[9])
            outcome = reference[n]
            if status == 1:
                kind, want = 1, rust_str(outcome[4:]).encode()
            elif status == 0 and outcome.startswith('ok'):
                sizes = [int(v) for v in re.findall(r': ([0-9]+)', outcome)]
                kind, want = 3, struct.pack('<9Q', *sizes)
            elif status == 0:
                kind, want = 6, rust_str(outcome[4:]).encode()
            else:
                assert status == 2 and outcome.startswith('err'), (n, last, outcome)
                kind, want = 4, b''
            blob = b''
            previous = [None]*7
            for c in calls:
                opts, a, b, classes, exports, dynsym, symbols, wdebug, st, cq = c
                blob += struct.pack('<II', int(opts), int(cq))
                for i, part in enumerate((a, b, classes, exports, dynsym, symbols, wdebug)):
                    # A part the previous call passed unchanged is 0xffffffff.
                    if i >= 2 and part == previous[i]:
                        blob += struct.pack('<I', 0xffffffff)
                        continue
                    previous[i] = part
                    data = b'' if part == '-' else bytes.fromhex(part)
                    blob += struct.pack('<I', len(data))+data
            rows.append(' '.join([*head, str(kind), want.hex() or '-', blob.hex()]))
    with (work/'hybrid_transcript.txt').open() as f:
        for line in f:
            parts = line.split()
            if parts[0] == 'case':
                flush()
                case = (parts[1:], [])
            else:
                case[1].append(parts[1:])
    flush()
    return '\n'.join(rows)+'\n'

def replay_after(literal):
    for line in AFTER.read_text().splitlines():
        n, apk, world, clear, start, end, count, kind, want, calls = line.split(' ')
        if start == '-': start, end, count = '0', '0', str(0xffffffff)
        w = b'' if world == '-' else bytes.fromhex(world)
        yield ('pub fn test_after_%s() -> bool:\n\treturn tv_after(apk: %s,start: %s,end: %s,count: %s,world: %s,has_world: %s,cleartext: %s,calls: %s,kind: %s,want: %s)\n'
            % (n, literal(bytes.fromhex(apk)), start, end, count, literal(w), 'true' if world != '-' else 'false',
               'true' if clear == '1' else 'false', literal(bytes.fromhex(calls)), kind, literal(b'' if want == '-' else bytes.fromhex(want))))
