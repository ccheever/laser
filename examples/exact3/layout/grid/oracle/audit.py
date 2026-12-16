"""Check the recorded solver claims against this checkout, without compiling."""
import csv
import gzip
import hashlib
import json
import os
import re
import struct
from collections import Counter
from pathlib import Path

import groups
from sizing_history import original


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def rows(name, delimiter='\t'):
    with open(name) as f:
        return list(csv.DictReader(f, delimiter=delimiter))


def sizing_sample():
    # Retain the original samples. Check the exact edited column even
    # when the fixed test's replacement spans several source lines.
    faults = rows('sizing/oracle/kmutate.tsv')
    def key(r):
        return tuple(r[k] for k in ('file','line','column','was','became'))
    follow = rows('oracle/provider-mutation-sample.tsv')
    checks = {key(r): r for r in follow}
    assert len(faults) == 240 and len(checks) == len(follow) == 19
    seeds = original('sizing/oracle/mutations.tsv').splitlines()
    def decode(s):
        return s.replace(r'\n','\n').replace(r'\t','\t')
    edits = {name: (decode(before), decode(after)) for _, name, before, after in (s.split('\t') for s in seeds)}
    for r in faults:
        line = original(r['file']).splitlines()[int(r['line'])-1]
        pos = int(r['column'])-1
        assert pos >= 0 and line.startswith(r['was'], pos)
        r['result'] = r['initial_result']
        if r['result'] == 'SURVIVED':
            check = checks.pop(key(r))
            name = check['follow_up']
            if name == 'equivalent':
                assert check['result'] == 'SURVIVED'
                continue
            if name == 'candidate_allocation_refusal':
                assert key(r)==('sizing/axis.lsrk','306','7','s.overflow','true')
            elif name == 'default_release_arithmetic':
                assert key(r)==('sizing/owner.lsrk','17','21','false','true')
            else:
                before, after = edits[name]
                source=original(r['file'])
                start=sum(map(len,source.splitlines(True)[:int(r['line'])-1]))+pos
                assert source.count(before)==1
                assert source.replace(before,after)==source[:start]+r['became']+source[start+len(r['was']):]
            assert check['result'] == 'refused'
            r['result'] = check['result']
    assert not checks
    verify_followups()
    return faults


def verify_followups():
    from seams import once
    recorded=json.loads(Path('oracle/sizing-followup.json').read_text())
    files=[Path('vendor/layout/unit/types.lsrk'),Path('vendor/layout/unit/lib.lsrk'),
           groups.schema,*groups.track_inputs(),*groups.sources([Path('sizing')])]
    source='\n'.join(original(p) for p in files)
    old='var candidates: Arena[u32]=arena_new(0)'
    limit=once(source,old,old.replace('(0)','(1)'))+'\n'+Path('oracle/sizing_refusal.lsrk').read_text()
    owner=source+original('sizing/owner.lsrk')
    assert recorded['limited0']==digest(limit)
    assert recorded['limited1']==digest(once(limit,'if s.overflow: return LU_SUM_MAX','if true: return LU_SUM_MAX'))
    assert recorded['default0']==digest(owner)
    assert recorded['default1']==digest(once(owner,'checked_math: bool=false','checked_math: bool=true'))
    assert recorded['owner_test']==digest(original('sizing/oracle/owner.rs'))


def sizing_checks(run):
    assert run['owner_allocation_refusal'] is True
    assert run['owner_cases']==len(Path('sizing/oracle/cases.tsv').read_text().splitlines())==25
    loan=run['rung3']['coverage_loan']
    assert set(loan)=={'skipped_lookup','replaced_answer','other_line'}
    assert all('grid_auto_repeat_reserves_fill_tracks_and_collapses_fit_gutters' in failed
               for failed in loan.values())
    assert run['rung3']['adapter_traces']==run['rung2']['axes']==64
    probes = run['edge_probes']
    methods = 'init step need intrinsic contribute area edges another edge finish'.split()
    assert probes['checked_methods'] == probes['rust_fallbacks_refused'] == methods
    assert probes['finalizer_only_refused'] is True
    assert probes['discarded_finalizer_refused'] is True
    modes = {'debug','release','debug_wrapping','release_checked'}
    assert set(probes['altered_k_outputs']) == set(probes['modes']) == modes
    sweep=run['release_sweep']
    assert sweep['generator_sha256']==digest(Path('sizing/oracle/sweep.rs').read_text())
    for checked, wrapping in [('debug','debug_wrapping'),('release_checked','release')]:
        for count in ('panics','axis_panics'):
            assert sweep[checked][count] > sweep[wrapping][count]
    assert sweep['release']['exported_cases']==run['owner_cases']
    # Changing debug assertions alone must preserve all outcomes.
    for base, mixed in [('release', 'debug_wrapping'), ('debug', 'release_checked')]:
        assert probes['modes'][base] == probes['modes'][mixed]
        assert {k: v for k,v in sweep[base].items() if k != 'exported_cases'} == sweep[mixed]
    for mode in modes:
        assert min(sweep[mode]['cases'],sweep[mode]['axes'])>=1_000_000
        assert min(sweep[mode][k] for k in ('max_weights','min_weights','frozen','axis_collects',
                                            'axes_done','axes_with_saturated_factors'))>0
        vectors = Path(f'sizing/oracle/edges-{mode}.tsv').read_text()
        assert len(vectors.splitlines()) == 108
        assert probes['modes'][mode] == dict(rows=108, sha256=digest(vectors))
    assert run['targets']['arena_axes'] == run['targets']['bounded_axes'] == run['rung2']['axes']


def sample(names, fresh):
    faults = rows('oracle/mutation-sample.tsv') + sizing_sample()
    place_edits = rows('place/oracle/stock/linux/kmutate.tsv')
    def signature(row):
        return tuple(sorted(row.items()))
    assert Counter(signature(r) for r in faults if r['file'].startswith('place/')) == Counter(
        map(signature, place_edits))
    reasons = rows('mutation-survivors.tsv')
    faults += rows('tracks/oracle/kmutate.tsv') + rows('oracle/shared-sample.tsv')
    reasons += [r for r in rows('tracks/mutation-survivors.tsv') if r['origin']=='kmutate']
    files = [str(p) for name in names for p in Path(name).glob('*.lsrk')]
    files += ['shared/coverage.lsrk', 'shared/lookup.lsrk','shared/walk.lsrk',
              'shared/baseline.lsrk','shared/baseline_owner.lsrk']
    assert set(files) == {r['file'] for r in faults}
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    # Two comparisons on one line can have identical edits. Require a
    # separate explanation for every occurrence, including duplicates.
    historical = Counter(key(r) for r in faults if r['result']=='SURVIVED')
    current = Counter(key(r) for r in fresh if r['result']=='SURVIVED')
    assert Counter(map(key,reasons)) == historical | current
    assert all(row['reason'] for row in reasons)
    replaced = {r['file'] for r in fresh}
    for r in faults:
        if r['file'] in replaced:
            continue  # The current sample checked each new line in sweep.verify.
        line = original(r['file']).splitlines()[int(r['line']) - 1]
        assert line.strip() == r['source'].strip(), r
        if r['result'] != 'refused':
            assert r['result'] == 'SURVIVED', r
    return len(files), Counter(r['result'] for r in faults)


def pending_sizing(pending):
    # These five edits share changed modules but neither their own K file
    # nor their own vector corpus changed. Do not count them as refusals.
    import fixed
    lines = Path('sizing/oracle/mutations.tsv').read_bytes().splitlines(keepends=True)
    witnesses = list(fixed.witnesses('sizing', fixed.inputs('sizing')))
    assert len(lines) == len(witnesses)
    expected = {}
    for line, (target, corpus) in zip(lines, witnesses):
        if target in ('sizing/spread.lsrk', 'tracks/math.lsrk') and corpus in (
                'sizing/oracle/traces.tsv', 'sizing/oracle/fractional.tsv'):
            case = line.decode().split('\t')[0]
            expected[fixed.sha(line)] = dict(target=target, corpus=corpus, case=case)
    assert len(expected) == 5 and expected == pending


def refusal_stages(pending):
    import fixed
    captured = rows('oracle/refusal-stages.tsv')
    assert len(captured) == 147
    vectors = Path('place/oracle/vectors.txt').read_text().splitlines()
    helpers = Path('place/oracle/phase_replay.lsrk').read_text()
    for group, count in [('place',40), ('sizing',107)]:
        table = Path(group)/'oracle/mutations.tsv'
        seeds = [line for line in table.read_bytes().splitlines(keepends=True)
                 if fixed.sha(line) not in pending.get(group, {})]
        reports = [r for r in captured if r['group'] == group]
        assert len(seeds) == len(reports) == count
        for seed, record in zip(seeds, reports):
            assert record['seed_sha256'] == fixed.sha(seed)
            case = seed.decode().split('\t')[0]
            test = record['test']
            assert record['stage'] in ('fast', 'full')
            if group == 'sizing':
                assert test == 'test_gd_sz_' + case
            else:
                # Placement runs the shared phase helpers before the
                # selected vector family, even for an extent mutation.
                assert record['stage'] == 'fast'
                if f'pub fn {test}() -> bool:' not in helpers:
                    index = int(test.rsplit('_',1)[1])
                    assert 0 <= index < len(vectors) and vectors[index].split()[0] == case
                    assert test == f'test_gd_{case}_{index}'
    full = [r['test'] for r in captured if r['stage'] == 'full']
    assert full == ['test_gd_sz_' + case for case in ('initial','exact_boundary','saturated','empty_span')]
    print('Fixed refusals by stage', dict(Counter(r['stage'] for r in captured)))


def replay_checks(group, result, pending=None):
    assert set(result['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}, group
    lines=(group/'oracle/mutations.tsv').read_text().splitlines()
    if pending:
        assert group.name == 'sizing'
        pending_sizing(pending)
        lines = [line for line in lines if digest(line+'\n') not in pending]
    faults=[line.split('\t') for line in lines]
    rejected=result['rejected']
    assert len(rejected)==len(lines)>0, group
    if group.name=='tracks':
        assert [row[0] for row in faults]==rejected
        assert result['sha256']==digest((group/'oracle/vectors.tsv').read_text())
    elif group.name=='sizing':
        expected=[dict(refused_by=row[0],mutation=row[1]) for row in faults]
        assert expected==rejected
        for key in ('traces','fractional'):
            assert result['vectors_sha256'][key]==digest((group/'oracle'/(key+'.tsv')).read_text())
    elif group.name=='place':
        expected=[[s.replace(r'\t','\t') for s in row[1:]] for row in faults]
        assert expected==[item[:2] for item in rejected]
        assert all(item[2]>0 for item in rejected)
    else:
        assert lines==rejected, group
    return len(rejected)


def geometry_checks(group, run):
    oracle = group/'oracle'
    folder = oracle/'full'
    base = groups.production([group], groups.schema.read_text(), distribution=False)
    codec = ''.join('\n'+(folder/f).read_text() for f in ('codec.lsrk','entry.lsrk'))
    probe = base+'\n'+(oracle/'boundary.lsrk').read_text()+codec
    assert digest(probe) == run['rung1']['source_sha256']
    vectors = (oracle/'vectors.tsv').read_text()
    assert digest(vectors) == run['rung2']['vector_sha256']
    assert len(vectors.splitlines()) == run['adapter_rows']
    full = run['full']
    assert full['passed'] and full['reference'] == full['rung3']['grid']
    for key in ('rust','compiler','rustc'):
        assert full[key] == run[key]
    assert digest(base+codec+'\n'+(folder/'guards.lsrk').read_text()) == full['rung1']['sha256']
    result = full['rung2']
    assert set(result['arms']) == set(run['rung2']['arms'])
    raw = gzip.decompress((folder/'vectors.bin.gz').read_bytes())
    assert hashlib.sha256(raw).hexdigest() == result['sha256']
    pos, counts = 0, Counter()
    while pos < len(raw):
        n, m, tag = struct.unpack_from('<III',raw,pos)
        assert 1 <= n <= 4096 and m <= 48
        counts[str(tag)] += 1
        pos += 8+4*(n+m)
    assert pos == len(raw) and counts == result['by_operation']
    assert sum(counts.values()) == result['vectors'] == result['wasm']
    assert result['tests'] == sum((n+19)//20 for n in counts.values()) + result['guard_tests']
    assert sorted(map(int,counts)) == full['skipped_calls_refused'] == list(range(1,28))
    seeds = (folder/'mutations.tsv').read_text().splitlines()
    assert [r['seed'] for r in result['refused']] == seeds and seeds
    return result['tests'], len(seeds)


def placement_reports(group, run):
    # Keep the supplier's Linux captures and the lead's macOS captures separate.
    if run['fixtures']['host'].startswith('macOS-'):
        folder = Path('oracle/placement-macos')
        return folder/'evidence.json', folder/'retirement.json', folder/'stress.json'
    return group/'evidence.json', group/'oracle/stock/retirement.json', group/'oracle/stress.json'


def placement_checks(group, run, *, current=True):
    oracle = group/'oracle'
    stock = oracle/'stock'
    fixtures, retired = run['fixtures'], run['retirement']
    evidence, retirement, stress = placement_reports(group, run)
    source = json.loads(evidence.read_text())
    integrated = json.loads(retirement.read_text())
    stressed = json.loads(stress.read_text())
    assert source['wasm_linker']['source']
    assert stressed['rung1'] == run['rung1']
    assert stressed['stress'] == dict(completed=3637, refused=459, steps=478914)
    for result in (source, fixtures, retired, integrated, stressed):
        assert result['host'] == fixtures['host']
        for key in ('rust', 'compiler', 'rustc'):
            assert result[key] == run[key]
    assert source['vectors_sha256'] == hashlib.sha256((oracle/'vectors.txt').read_bytes()).hexdigest()
    raw = gzip.decompress((stock/'vectors.txt.gz').read_bytes())
    assert hashlib.sha256(raw).hexdigest() == fixtures['sha256']
    assert len(raw.splitlines()) == fixtures['harvest']['unique']
    assert fixtures['repeat_boundaries'] == len((stock/'boundaries.txt').read_text().splitlines()) == 14
    assert fixtures['extent_boundaries'] == len((stock/'extent_boundaries.txt').read_text().splitlines()) == 5
    controls = fixtures['audit_controls']
    assert set(controls) == {'A7', 'A9', 'A10', 'A12-edge'}
    assert all(c['failed'] > 0 and c['domain'] for c in controls.values())
    extra = fixtures['stock']
    assert extra['ok'] and not extra['failed'] and set(extra['arms']) == set(run['rung2']['arms'])
    if current:
        from test_entries import validate_grid_report
        validate_grid_report(json.dumps(extra),['$WORK/stock.lsrk'],False)
    assert fixtures['wasm'] == extra['passed'] + run['rung2']['tests']
    assert run['adapter']['cases'] == 59
    assert run['adapter']['entries'] == run['adapter']['refused'] == 26
    assert run['owner_cycles'] == 258
    assert fixtures['wasm'] == 594 and extra['passed'] == 106
    assert 'coverage' in run['adapter']['skipped_calls_refused']
    assert run['adapter']['zero_delta_refused'] is True
    assert len(set(run['adapter']['skipped_calls_refused'])) == 24
    assert run['adapter']['retirement_skips_refused'] == ['retire', 'release']
    assert integrated['rung3'] == run['rung3']
    assert retired['owner_sha256'] == integrated['owner_sha256'] == hashlib.sha256((group/'owner.lsrk').read_bytes()).hexdigest()
    assert retired['prefixes'] == integrated['prefixes'] == [
        'dense=false, prefixes=225, mismatches=0, max=90',
        'dense=true, prefixes=215, mismatches=0, max=90']
    added = retired['additional_prefixes']
    assert added == integrated['additional_prefixes'] and len(added) == len(set(added)) == 16
    schedules = retired['prefixes'] + added
    assert all(', mismatches=0,' in row for row in schedules)
    stops = sum(int(row.split('prefixes=')[1].split(',')[0]) for row in schedules)
    assert stops == retired['total_prefixes'] == integrated['total_prefixes'] == 2924
    seeds = (stock/'mutations.tsv').read_text().splitlines()
    assert retired['rejected'] == seeds and len(seeds) == 5
    assert all(row.endswith('\trefused') for row in seeds)
    return extra['passed'], len(seeds) + len(controls)


def placement_snapshot(result):
    # A clean run stages the placement group outside its source tree.
    # Compare commands after resolving the two spellings of the compiler
    # pin. Keep the complete revision, argument order and invocation count.
    encoded = json.dumps(result)
    normalized = re.sub(r'\$CARGO_TARGET_DIR/grid-place-[a-z0-9_]{8}/',
                        '$CARGO_TARGET_DIR/grid-place-$ID/', encoded)
    snapshot = json.loads(normalized)
    pin = snapshot['compiler']
    assert pin == snapshot['fixtures']['compiler'] == snapshot['retirement']['compiler']
    for section in ('fixtures', 'adapter', 'retirement'):
        commands = snapshot[section]['commands']
        snapshot[section]['commands'] = [
            'printenv K_PIN' if cmd == 'printenv GRID_COMPILER_COMMIT' else cmd for cmd in commands]
    assert snapshot['fixtures']['stock'].pop('elapsed_ms') > 0
    return snapshot


def published_snapshot(recorded, current):
    # The provider may still publish its Update 5 run. Check every result
    # against the live run without claiming its compiler is current.
    previous = '91ed8193ec878057442a32463ff2c33e4a7b57be'
    assert recorded['compiler'] in (previous, current['compiler'])
    assert {k:v for k,v in recorded.items() if k != 'compiler'} == {
        k:v for k,v in current.items() if k != 'compiler'}


def validate_pins(data):
    # The compiler can change between a clean suite and its separate comparisons.
    compiler = os.environ.get('GRID_COMPILER_COMMIT') or os.environ.get('K_PIN')
    for key, pin in [('compiler', compiler), ('rust', os.environ.get('EXACT3_PIN'))]:
        if pin and data[key] != pin:
            raise ValueError(f"evidence.json records {key} {data[key]}, expected {pin}")
    mixed = json.loads(Path('oracle/mixed.json').read_text())
    published = json.loads(Path('lanes/oracle/mixed.json').read_text())
    assert published['compiler'] == json.loads(Path('lanes/evidence.json').read_text())['compiler']
    published_snapshot(published, mixed)
    assert mixed['seeds'] == 512 and mixed['budgets'] == [1, 4294967295]
    assert mixed['cases'] == mixed['seeds'] * len(mixed['budgets'])
    for path in ('oracle/stress.json', 'oracle/matrix.json', 'oracle/handoffs.json',
                 'oracle/mixed.json', 'oracle/geometry-run.json', 'oracle/sizing-followup.json'):
        result = json.loads(Path(path).read_text())
        for key in ('rust', 'compiler', 'rustc'):
            if key == 'rustc' and path in ('oracle/matrix.json', 'oracle/mixed.json', 'oracle/sizing-followup.json'):
                continue
            if result[key] != data[key]:
                raise ValueError(f"{path} records {key} {result[key]}, expected {data[key]}")


def shared_checks(data,coverage):
    import seams
    table=rows('SEAMS.tsv')
    assert [r['seam'] for r in table]==['Placement.coverage','GridFrame.children_of','GridBaselines.shared']
    assert [r['kind'] for r in table]==['map','callback','map']
    lengths={r['rust_path']:int(r['rust_lines']) for r in coverage if r['kind']=='src'}
    changed=set()
    sizes=[]
    for item in table:
        paths=item['rows waiting'].split(',')
        assert item['state']=='adopted' and len(set(paths))==len(paths)
        size=sum(lengths[path] for path in paths)
        assert size==int(item['lines waiting'])
        sizes.append(size)
        changed.update(paths)
    assert sizes==sorted(sizes,reverse=True)
    assert len(changed)==6 and sum(lengths[p] for p in changed)==5325
    # Independent run of the installed, post-adoption adapters. Commands
    # differ, but both paths must exercise exactly the same joined units.
    adopted=json.loads(Path('oracle/seam-runs/adopted.json').read_text())
    for key in ('compiler','rust','rustc','base','schema','joined','providers','shared','rung3'):
        assert data[key]==adopted[key],key
    checks=data['shared']
    owner=checks['owner']
    assert owner['sha256']==digest(seams.covered_cells())
    assert owner['walk']['sha256']==digest(seams.walk_source())
    assert owner['baselines']['sha256']==digest(seams.baseline_source())
    assert checks['inputs']==seams.inputs()
    total=0
    for name,tests,refusals in [('coverage',5,2),('walk',3,1),('baseline',3,3)]:
        probe=checks[name]
        assert set(probe['arms'])=={'native-o3','native-asan-ubsan','pilot'}
        assert probe['tests']==probe['wasm']==tests and probe['refusals']==refusals
        total+=tests
        stage=json.loads(Path('oracle/seam-runs',name+'.json').read_text())
        # Each interface was adopted on Update 6. Check the recorded pin
        # independently of the current compiler used for the joined suite.
        assert stage['compiler']=='335a4d4504eec71fe52b2eec6c4cfcbad0c7b039'
        assert stage['rust']==data['rust'] and stage['rustc']==data['rustc']
        # Group status is historical. Compare executed bodies and test results.
        for key in ('exact-layout-grid','exact-layout-block','bypassed','support_adapter_rows',
                    'lanes_cases','patch_cases'):
            assert stage['rung3'][key]==data['rung3'][key]
        assert stage['shared'][name]['wasm']==tests
    assert checks['retirement']==dict(prefixes=2924,skipped_lookup_refused=True,zero_answer_refused=True)
    assert checks['traversal']==dict(principal=36,measured=27,skipped_begin_refused=True,wrong_selector_refused=True)
    assert checks['maps']==dict(maps=4,replies=16416,skipped_store_refused=True,
                                skipped_lookup_refused=True,zero_answer_refused=True)
    print('Shared consumers',len(changed),'unique rows,',sum(lengths[p] for p in changed),'lines')
    print('Shared tests per arm including Wasm',total)
    return total

def supplemental(data):
    """Validate captures independently of whether the implementations agreed."""
    import arithmetic
    import name_controls
    import job_loans
    job_loans.audit(data)
    comparisons = json.loads(Path('oracle/arithmetic.json').read_text())
    answers = json.loads(Path('oracle/name-controls.json').read_text())
    for report in [comparisons, answers]:
        for key in ('compiler', 'rust', 'rustc', 'base'):
            assert report[key] == data[key], key
    assert answers['rung1'] == data['rung1']
    controls = answers['controls']
    adapter = Path('oracle/adapter/named_lines.rs').read_text()
    names = re.findall(r'\bpub fn (\w+)\(', adapter)
    assert controls['adapter_sha256'] == digest(adapter)
    assert controls['probe_sha256'] == digest(Path('oracle/name_controls.rs').read_text())
    assert controls['entries'] == controls['refused'] == names and set(names) == set(name_controls.stock)
    print('Named-lines Rust answer substitutions refused', len(names))
    assert comparisons['published'] == data['providers']
    assert comparisons['drivers_sha256'] == {k: digest(t) for k, t in arithmetic.inputs().items()}
    results = comparisons['arithmetic']
    modes = {(d, c) for d in (False, True) for c in (False, True)}
    assert len(results) == 8
    for variant in ['published', 'tracks_explicit']:
        group = [r for r in results if r['variant'] == variant]
        assert {(r['debug_assertions'], r['overflow_checks']) for r in group} == modes
        for r in group:
            assert arithmetic.matches(r, r['overflow_checks']) == r['matches']
        failures = sum(not r['matches'] for r in group)
        print('Arithmetic', variant, 'modes with differences', failures, 'of 4')
        for r in group:
            assert r['edge'].split()[0] == r['edge'].split()[1]
            assert r['rust_panics'] == r['k_panics']
            assert r['reply_mismatches'] == r['state_mismatches_on_equal_reply'] == 0
            assert r['matches'] == (variant == 'tracks_explicit' or r['debug_assertions'] == r['overflow_checks'])


def build_checks(landed, names, data):
    capture = json.loads(Path('oracle/build.json').read_text())
    for pin in ('compiler', 'base'):
        assert capture[pin] == data[pin], pin
    commands = [
        '$LASER build $WORK/grid.lsrk --release --lean --json --static-lib $WORK/libgrid.a',
        '$LASER build $WORK/grid.lsrk --release --lean --json --target=wasm32 -o $WORK/grid.wasm',
    ]
    assert capture['commands'] == commands and capture['rung3'] is None
    assert [c for c in data['commands'] if '$WORK/grid.lsrk' in c] == commands
    text, owners = groups.target_source(landed, names)
    measured, combined = capture['build_targets'], data['build_targets']
    assert measured['sha256'] == combined['sha256'] == digest(text)
    assert measured['owners'] == combined['owners'] == owners
    # Native archivers can give the same object different symbol index headers.
    for target in ('native', 'wasm32'):
        report, other = measured[target], combined[target]
        assert report['bytes'] > 8 and other['bytes'] > 8
        assert report['approved'] == other['approved'] > 0
        assert report['residual'] == other['residual'] >= 0
    assert measured['wasm32']['bytes'] == combined['wasm32']['bytes']
    print('Joined native and wasm32 builds with Lean, owners', len(owners))


def validate(rust, names, base):
    landed = groups.inventory(rust)
    data = json.loads(Path('evidence.json').read_text())
    validate_pins(data)
    import fixed, sweep
    fixed.verify(data)
    fresh = sweep.verify()
    assert data['base'] == base
    build_checks(landed, names, data)
    assert data['schema']['sha256'] == hashlib.sha256(groups.schema.read_bytes()).hexdigest()
    assert data['groups'] == {p.name: 0 for p in landed}
    assert data['joined']['sources'] == list(map(str, groups.sources(landed)))
    assert data['joined']['sha256'] == digest(groups.joined_source(landed, names))
    assert data['rung1']['source_sha256'] == digest(names + Path('names/owner.lsrk').read_text())
    assert data['rung2']['vector_sha256'] == digest(Path('oracle/vectors.tsv').read_text())
    sources=groups.provider_sources()
    for key,(unit,_) in sources.items():
        assert digest(unit)==data['providers'][key]['sha256'],key
    tests=data['rung2']['tests']
    pending = data.get('fixed_pending', {})
    assert set(pending) <= {'sizing'} and all(pending.values())
    if pending:
        assert data['fixed_fast'] == ['place','sizing']
        refusal_stages(pending)
    total=replay_checks(Path('.'),data['rung2'])
    for group in landed:
        run = data['group_evidence'][group.name]
        tests+=run['rung2']['tests']
        total+=replay_checks(group,run['rung2'],pending.get(group.name))
        for key in ('rust', 'compiler', 'rustc'):
            assert run[key] == data[key], (group, key, run[key], data[key])
        if group.name == 'place':
            supplier = json.loads((group/'evidence.json').read_text())
            assert supplier['fixtures'] == json.loads((group/'oracle/stock/evidence.json').read_text())
            current = placement_reports(group, run)[0]
            recorded = groups.summary(group, current, False)
            assert placement_snapshot(run) == placement_snapshot(recorded)
            # Check both hosts, counting the cases just once.
            for path in (group/'evidence.json', Path('oracle/placement-macos/evidence.json')):
                if path == current:
                    continue
                other = groups.summary(group, path, False)
                placement_checks(group, other, current=False)
                fields = ('rust', 'rustc', 'compiler', 'rung1', 'rung2', 'owner_cycles', 'wasm')
                # The quick stage stops at its first differing test. A
                # full fallback returns the supplier's entire failure count.
                if 'place' in data.get('fixed_fast', []):
                    published = other['rung2']['rejected']
                    measured = run['rung2']['rejected']
                    assert len(published) == len(measured) == 40
                    for old, new in zip(published, measured):
                        assert old[:2] == new[:2] and old[2] > 0 and new[2] in (1, old[2])
                    other['rung2'] = dict(other['rung2'], rejected=measured)
                published_snapshot({k:other[k] for k in fields}, {k:run[k] for k in fields})
                assert other['retirement']['additional_prefixes'] == run['retirement']['additional_prefixes']
        elif group.name == 'geometry':
            assert run == groups.summary(group, Path('oracle/geometry-run.json'), False)
        elif group.name in ('lanes','support','lane_updates','patch','position','simple','frame'):
            published_snapshot(groups.summary(group, group/'evidence.json', False), run)
        if group.name=='sizing':
            sizing_checks(run)
        if group.name=='frame':
            code=groups.production([Path('geometry')],groups.schema.read_text(),distribution=False)
            code=code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in groups.sources([group]))
            assert digest(code)==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['rung2']['vectors']==run['rung2']['wasm']
        if group.name in ('geometry','place'):
            check = geometry_checks if group.name=='geometry' else placement_checks
            added, mutations = check(group,run)
            tests += added
            total += mutations
        if group.name=='lanes':
            code=groups.module_source(group)
            owner=code.replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'+(group/'owner.lsrk').read_text()
            assert digest(code)==run['rung1']['source_sha256']
            assert digest(owner)==run['rung1']['waterfall']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert run['harvest']['cases']==data['rung3']['lanes_cases']
            assert len(run['harvest']['cases'])==8
            from runpy import run_path
            traces=run_path('lanes/oracle/scenarios.py')['traces']
            assert (group/'oracle/phases.tsv').read_text().splitlines()==list(traces())
            assert run['owner_cycles']==len(list(traces()))
        if group.name=='simple':
            deps='\n'.join(Path(f).read_text() for f in ['vendor/layout/api/shared.lsrk','vendor/layout/unit/types.lsrk','vendor/layout/unit/lib.lsrk'])
            code=deps.replace('@export_abi\n','')+'\n'+'\n'.join(f.read_text() for f in groups.sources([group]))
            assert digest(code)==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            traces=(group/'oracle/traces.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert digest(traces)==run['trace_coverage']['sha256']
            assert len(traces.splitlines())==run['trace_coverage']['traces']
            assert len(vectors.splitlines())==run['harvest']['distinct']
            assert run['rung2']['wasm']==len(vectors.splitlines())+len(traces.splitlines())
            assert run['adapter_rows']==dict(decisions={'1':92,'0':62},snapshots=110)
            assert run['harvest']['cases']==data['rung3']['patch_cases']
        if group.name=='position':
            assert run['adapter_rows']==216
            assert digest(groups.position_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
        if group.name=='patch':
            assert digest(groups.patch_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
            assert run['harvest']['cases']==data['rung3']['patch_cases']
            traces=(group/'oracle/traces.tsv').read_text()
            assert digest(traces)==run['trace_coverage']['sha256']
            assert len(traces.splitlines())==run['trace_coverage']['traces']
            assert run['rung2']['wasm']==run['harvest']['distinct']+run['trace_coverage']['traces']
        if group.name=='lane_updates':
            assert digest(groups.update_source())==run['rung1']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            assert len(vectors.splitlines())==run['harvest']['distinct']==run['rung2']['wasm']
            assert Counter(row.split('\t')[0] for row in vectors.splitlines())==run['harvest']['kinds']
            assert run['harvest']['cases']==data['rung3']['lanes_cases']
            from runpy import run_path
            traces=run_path('lane_updates/oracle/scenarios.py')['traces']
            assert (group/'oracle/traces.tsv').read_text().splitlines()==list(traces())
            assert run['owner_traces']==len(list(traces()))
        if group.name=='support':
            code=groups.module_source(group)
            owner=groups.schema.read_text()+'\n'+(group/'guards.lsrk').read_text()+'\n'+(group/'owner.lsrk').read_text()
            assert digest(code)==run['rung1']['source_sha256']
            assert digest(owner)==run['rung1']['holds']['source_sha256']
            vectors=(group/'oracle/vectors.tsv').read_text()
            assert digest(vectors)==run['rung2']['vector_sha256']
            kinds=Counter(r.split('\t')[0] for r in vectors.splitlines())
            assert kinds['7']==run['owner_cycles']
            extra=json.loads(Path('oracle/handoffs.json').read_text())
            for key in ('rust','compiler','rustc','rung3'):
                assert extra[key]==data[key],key
            assert extra['support_handoffs']==dict(pool=kinds['6'],release=kinds['7'])
            tree=Path('tracks/oracle/uncached-seed-1.txt')
            assert extra['ignored_block']['identical_tree_output']==hashlib.sha256(tree.read_bytes()).hexdigest()
            assert sum(kinds[str(i)] for i in range(1,6))==data['rung3']['support_adapter_rows']
        if group.name=='place':
            files=groups.sources([group])
            base=groups.schema.read_text()+''.join(f.read_text() for f in files[:2])
            assert digest(base)==run['rung1']['source_sha256']
            from seams import covered_cells
            assert digest(covered_cells())==run['rung1']['cells']['source_sha256']
            assert run['rung1']['cells']['source_sha256']==data['shared']['owner']['sha256']
    integration = data['rung3']
    coverage = groups.coverage_rows()
    complete = {r['rust_path'] for r in coverage if r['kind']=='src' and r['status']=='complete'}
    partial = {r['rust_path'] for r in coverage if r['kind']=='src' and r['status']=='partial'}
    assert complete.isdisjoint(partial)
    assert complete | partial == set(integration['bypassed'])
    assert partial == set(integration['partial'])
    assert partial <= {'layout/grid/src/sizing.rs'}
    for row in coverage:
        if row['rust_path'] in partial:
            assert row['rung']=='3' and [row['notes']]==integration['partial'][row['rust_path']]
        elif row['kind']=='src':
            assert row['status']=='complete' and row['rung']=='3'
    for path, methods in integration['partial'].items():
        assert methods and len(methods)==len(set(methods)),path
    for crate in ('exact-layout-grid','exact-layout-block'):
        suite = integration[crate]
        assert suite['passed'] > 0 and not suite['failed']
    tests+=shared_checks(data,coverage)
    supplemental(data)
    print('Group paths, source manifests, compiler pins and coverage agree')
    print('Rung 3 modules',len(complete),'complete,',len(partial),'partial')
    print('Replay tests per native, sanitized and Pilot build',tests)
    controls = data.get('fixed_controls_reused', {})
    if controls:
        assert controls == {'place':9} and 'place' not in data['fixed_reused']
    reused = sum(data.get('fixed_reused', {}).values()) + sum(controls.values())
    print('Fixed mutations rejected',total,'reused',reused,'pending',sum(map(len,pending.values())))
    print('Historical sampled K files and outcomes', *sample(['names', *landed], fresh))
