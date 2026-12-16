"""Verify portable transitions, then build the native persistent owner."""
import csv
import json
import os
from pathlib import Path
import struct
from bounded import bounded
from dependencies import diagnostic_text


def byte_string(words):
    packed = struct.pack('<'+'I'*len(words), *words)
    return ''.join('\\x%02x' % byte for byte in packed)


def payload(group, raw, info):
    if group == 'ties':
        actions = bytearray()
        entries = 0
        drains = 0
        for tag, *values in csv.reader(raw.splitlines()):
            if tag == 'clear':
                drains += 1
                actions.extend(struct.pack('<I', 2))
                continue
            assert tag in ('add', 'read')
            entries += tag == 'add'
            site, ai, ag, bi, bg = map(int, values[:-1])
            key = bytes.fromhex(values[-1])
            actions.extend(struct.pack('<7I', int(tag == 'read'), site, ag, ai, bg, bi, len(key)))
            actions.extend(key)
        info.update(entries=entries, drains=drains)
        packed = ''.join('\\x%02x' % byte for byte in actions)
        return f'\npub fn test_gs_queue() -> bool:\n\treturn gs_test_ties(b"{packed}")\n'
    if group == 'holds':
        pairs = list(csv.reader(raw.splitlines()))
        info['pairs'] = len(pairs)
        packed = byte_string([int(value) for pair in pairs for value in pair])
        return f'\npub fn test_gs_holds() -> bool:\n\treturn gs_test_pairs(b"{packed}")\n'
    if group == 'slots':
        rows = list(csv.reader(raw.splitlines()))
        info['probes'] = len(rows)
        tests = ''
        for width in ('64', '512'):
            packed = byte_string([int(n) for row in rows if row[0]==width for n in row])
            tests += f'\npub fn test_gs_slots_{width}() -> bool:\n\treturn gs_test_directory(b"{packed}")\n'
        return tests
    cases = []
    for tag, *words in csv.reader(raw.splitlines()):
        if tag == 'start':
            cases.append([])
        else:
            assert tag == 'step'
        cases[-1].extend(map(int, words))
    tests = ''
    for i, words in enumerate(cases):
        assert len(words) == 3+words[2]*4
        tests += f'\npub fn test_gs_trace_{i}() -> bool:\n\treturn gs_test_pages(b"{byte_string(words)}")\n'
    info.update(traces=len(cases), operations=sum(case[2] for case in cases))
    return tests


def assemble(group, raw, vectors):
    name, unit, transitions, dest = {
        'ties': ('GsWork', 'ties', 'ties', 'queue'),
        'slots': ('GsSlots', 'directory', 'directory', 'cells'),
        'page': ('GsSlab', 'slab', 'slab', 'owner'),
        'holds': ('GsHolds', 'holds', 'stack', 'loans'),
    }[group]
    here = Path('oracle') / group
    assert raw == (here/'vectors.csv').read_text()
    info = dict(rejected=[])
    tests = (here/'replay.lsrk').read_text() + payload(group, raw, info)
    folder = {'slots': Path('base/page'), 'page': Path('base/page'), 'holds': Path('holds'), 'ties': Path('base')}[group]
    src = Path('types.lsrk').read_text()+'\n'+(folder/(transitions+'.lsrk')).read_text()
    if group == 'ties':
        # The portable exports already live in libgs. This owner calls the
        # same implementations with module-private linkage.
        ops = (folder/'work.lsrk').read_text().replace('@export_abi\npub fn ', 'fn ')
        src += '\n' + diagnostic_text()
        src += '\n' + ops + '\n' + (folder/'counters.lsrk').read_text()
        charges = [row[1:] for row in csv.reader(vectors.splitlines())
                   if row[0] == 'counter']
        inputs = byte_string([int(n) for row in charges for n in row])
        info['counter_rows'] = len(charges)
        tests += '\n' + (here/'counts.lsrk').read_text()
        tests += f'\npub fn test_gs_charges() -> bool:\n\treturn gs_test_charges(b"{inputs}")\n'
    binding = 'directory_owner.lsrk' if group == 'slots' else 'owner.lsrk'
    owner = src+'\n'
    if group == 'ties':
        from records import declarations
        owner += declarations()['GsColumnCounters'][0]+'\n'
    owner += (folder/binding).read_text()
    return name, unit, dest, info, tests, src, owner


def check_binding(group, work, unit, dest, run):
    # Instantiate the generated session itself, including its empty state,
    # reset and publication behavior, before linking it into the workspace.
    exe = work/(group+'-session')
    path = work/dest/(unit+'.rs')
    run('env', 'STORE_OWNER='+str(path), 'rustc', '--edition=2021',
        Path('oracle')/group/'session.rs', '-L', work, '-l', 'static='+unit, '-o', exe)
    return run(exe)


def check_owner(group, work, run, verify, digest):
    raw = (work/(group+'.csv')).read_text()
    name, unit, dest, info, tests, src, owner = assemble(group, raw, (work/'vectors.csv').read_text())
    here = Path('oracle') / group
    # The group's standalone sweep already adds this client to assemble().
    # Include it here only for the combined arena and bounded executions.
    if group == 'holds':
        tests += '\n' + Path('holds/oracle/review/lending.lsrk').read_text()
    info["vectors_sha256"] = digest(raw)
    suite = work/(group+'-tests.lsrk')
    suite.write_text(src+'\n'+tests)
    laser = os.environ['LASER']
    result = json.loads(run(laser, 'test', suite, '--json'))
    assert result['ok'] and result['passed'] == tests.count('pub fn test_gs_')
    info.update(tests=result['passed'], arms=result['arms'], source_sha256=digest(owner))
    import faults
    cached = info['verified_inputs'] = []
    for line in (here/'mutations.tsv').read_text().splitlines():
        label, old, new = line.split('\t')
        assert old in src
        mutant = work/(label+'.lsrk')
        mutant.write_text(src.replace(old,new)+'\n'+tests)
        if faults.matches(mutant, True):
            cached.append(label)
        else:
            result = json.loads(run(laser, 'test', mutant, '--json', reject=True))
            assert not result['ok'] and result['failed'] > 0
        info['rejected'].append(label)
    source = work/(unit+'.lsrk')
    source.write_text(owner)
    build = json.loads(run(laser, 'build', source, '--owner', name, '--release',
                           '--lean', '--emit-abi', work/dest, '--static-lib',
                           work/('lib'+unit+'.a'), '--json'))
    assert build['verification_mode'] == 'lean4'
    output = check_binding(group, work, unit, dest, run)
    if group == 'ties':
        seed, accepted, refused = map(int, output.strip().split(','))
        assert accepted + refused == 1_000_000 and accepted and refused
        info['key_cases'] = dict(seed=seed, accepted=accepted, refused=refused)
    info['native_session'] = 'passed'
    lean = build['lean_ir']
    info['native'] = dict(approved=lean['approved'], residual=lean['total']-lean['approved'])
    info['wasm32'] = verify(suite,'wasm32')
    module = work/(group+'.wasm')
    run(laser, 'build', suite, '--target=wasm32', '--release', '--lean', '-o', module)
    info['wasm_tests'] = int(run('node', 'oracle/wasm.js', module))
    assert info['wasm_tests'] == info['tests']
    code, cases = bounded(group, src, tests)
    borrowed = work/('bounded_'+group+'.lsrk')
    borrowed.write_text(code+'\n'+cases)
    arms = json.loads(run(laser, 'test', borrowed, '--json'))
    assert arms['ok'] and arms['passed'] == cases.count('pub fn test_gs_')
    module = borrowed.with_suffix('.wasm')
    info['bounded'] = dict(source_sha256=digest(code), arms=arms['arms'],
                           tests=arms['passed'], wasm32=verify(borrowed, 'wasm32'))
    run(laser, 'build', borrowed, '--target=wasm32', '--release', '--lean', '-o', module)
    count = int(run('node', 'oracle/wasm.js', module))
    assert count == arms['passed']
    info['bounded']['wasm_tests'] = count
    return info
