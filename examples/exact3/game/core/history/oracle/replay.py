"""Turn frozen, whitespace-delimited Rust observations into three-arm cases."""
from pathlib import Path


def literal(s):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in bytes.fromhex(s)) + '"'


def named_args(labels, values):
    names = labels.split()
    if len(names) != len(values):
        raise ValueError(f'expected {labels!r}, got {values!r}')
    return ', '.join(f'{name}: {value}' for name, value in zip(names, values))


def case(op, *v):
    traces = {
        'fork': 'start credit request refused foreign tick confirmed sealed',
        'poison': 'start interrupted step checkpoint restore now next same',
        'capture': 'n later opened value restored count',
        'tally': 'before value kept opened',
        'interrupt': 'which start now next cause',
        'loaded': 'bytes ticks opened restored different confirmed next',
        'retry': 'ticks rerun delta shown held changed armed reset empty now held_x final_x',
        'retire': 'level start now count order',
    }
    if op == 'hooks':
        n, *ticks = v
        return ([f'var want: FixedArray[u64, {len(ticks)}]=fixed_new()'] +
                [f'want[{i}]={tick}' for i, tick in enumerate(ticks)] +
                [f'return gc_history_hook_trace(n: {n}, expected: want.as_slice())'])
    if op in ('metadata', 'session', 'make', 'route', 'admit', 'retain'):
        values = [literal(x[1:]) if x.startswith('x') else x for x in v]
        labels = {'metadata': 'hz chance code shape wire',
                  'session': 'id a b save first next v1 v2 v3 v4',
                  'make': 'id n digest loaded opened refused',
                  'route': 'src report accepted logic content',
                  'retain': 'id key a b v1 s1 v2 s2 v3 s3 v4 s4 v5 s5 v6 s6 first next',
                  'admit': 'id a b before after seen first next'}[op]
        if op == 'retain':
            subset = 'id key a b v1 s1 v4 s4 first next'
            fields = dict(zip(labels.split(), values))
            call = named_args(subset, [fields[k] for k in subset.split()])
            return [f'if not gc_history_directory({call}): return false',
                    f'return gc_history_retain_trace({named_args(labels, values)})']
        return [f'return gc_history_{op}_trace({named_args(labels, values)})']
    if op == 'game':
        values = [literal(x[1:]) if x.startswith('x') else x for x in v]
        labels = 'game name count id columns looks resources expected raw change before value added changed'
        return [f'return gc_history_game_trace({named_args(labels, values)})']
    if op in traces:
        labels = traces[op]
        args = named_args(labels, v)
        return [f'return gc_history_{op}_trace({args})']
    if op == 'identity':
        raw, code, at, a, b = v
        data = literal(raw[1:])
        body = [f'let r=gc_history_identity_read({data})',
                f'if r.code!={code} or r.at!={at} or r.logic!={a} or r.content!={b}: return false']
        if code == '0':
            body += ['var dst: FixedArray[u8, 16]=fixed_new()',
                     'if gc_history_identity_write(edit dst: dst.as_mut_slice(), logic: r.logic, content: r.content)!=16: return false',
                     f'return dst.as_slice().eq_at(0, {data})']
        return body if code == '0' else body + ['return true']
    if op == 'physics':
        return [f'return gc_physics_baseline({v[0]})=={v[1]}']
    if op == 'text':
        tag, a, b, text, expect = v
        n = len(expect) // 2
        return [f'var buf: FixedArray[u8, {n}]=fixed_new()',
                f'let n=gc_history_display(edit dst: buf.as_mut_slice(), tag: {tag}, a: {a}, b: {b}, text: {literal(text[1:])})',
                f'if n!={n} or not buf.as_slice().eq_at(0, {literal(expect)}): return false',
                f'return gc_history_parts(tag: {tag}, a: {a}, b: {b}, text: {literal(text[1:])}, expected: {literal(expect)})']
    if op == 'frames':
        total, *shown = map(int, v)
        body = []
        for i in range(max(total, 1)):
            tick = i + 1 if total else 0
            active = str(total > 0).lower()
            prior = str(shown[0] < tick).lower()
            body.append(f'let f{i}=gc_history_frame(left: {total-i}, go: {active}, ticked: {active}, paused: false, reported: {prior})')
            body.append(f'if f{i}.present!={str(tick in shown).lower()} or f{i}.last!={str(tick==total).lower()} or not f{i}.rig: return false')
        return body + ['return true']
    if op == 'confirm':
        now, before, at, status, value = v
        call = f'gc_sim_confirm(now: {now}, confirmed: {before}, through: {at})'
    elif op == 'restore':
        same, active, generation, recorded, tick, confirmed, status, value = v
        call = (f'gc_history_restore_check(same: {same}, active: {active}, generation: {generation}, '
                f'recorded: {recorded}, tick: {tick}, confirmed: {confirmed})')
    else:
        raise ValueError(op)
    return [f'let r={call}', f'return r.status=={status} and r.value=={value}']


def replay(vectors):
    tests = [Path(__file__).with_name(name).read_text() for name in ('metadata.lsrk', 'directory.lsrk', 'session.lsrk', 'initial.lsrk', 'fragments.lsrk', 'versions.lsrk', 'hooks.lsrk', 'chunks.lsrk', 'private.lsrk', 'ownership.lsrk', 'interruptions.lsrk', 'limits.lsrk', 'loaded.lsrk', 'ranks.lsrk', 'retries.lsrk', 'snapshots.lsrk', 'games.lsrk')]
    for i, line in enumerate(vectors.splitlines()):
        tests.append(f'pub fn test_gc_history_{i}() -> bool:\n')
        tests.extend('\t' + s + '\n' for s in case(*line.split()))
    return ''.join(tests)
