"""Per-file kmutate entry for the grid lead's names and shared modules."""
import csv
import io
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

import fixed
import seams

shared = {'coverage', 'lookup', 'baseline', 'baseline_owner', 'walk'}
index = Path('oracle/sweep-inputs.json')


def files():
    return sorted([*Path('names').glob('*.lsrk'),
                   *(Path('shared', k+'.lsrk') for k in shared)])


def inputs(path):
    # Hash only K and fixtures in this invocation. The historical samples
    # predate these keys and are never promoted to current-pin measurements.
    if path.parent.name == 'names':
        parts = fixed.inputs('names')
        extra = [Path('oracle/recheck.py')]
        if path.stem == 'owner':
            extra += [path, Path('oracle/owner.rs'), Path('oracle/stress.rs'),
                      Path('oracle/probe.rs'), Path('oracle/adapter/named_lines.rs'),
                      Path('oracle/imports.lsrk')]
    else:
        parts = {}
        key = path.stem
        if key in ('coverage', 'lookup'):
            extra = [Path('shared', s+'.lsrk') for s in
                     ('coverage','lookup','coverage_test','lookup_test','refusals')]
            extra += [Path('shared.lsrk'), Path('place/SOURCES'), *seams.sources([Path('place')])]
        elif key == 'walk':
            extra = [path, Path('shared/walk_test.lsrk'), Path('shared/walk_refusal.lsrk'),
                     seams.api/'shared.lsrk', seams.api/'tree/children.lsrk', seams.api/'tree/scan.lsrk']
        elif key == 'baseline':
            extra = [path, Path('shared/baseline_test.lsrk'), Path('shared/baseline_refusals.lsrk')]
        else:
            extra = [path, Path('shared/baseline.lsrk'), Path('oracle/adapter/distances.rs'),
                     Path('oracle/baseline_probe.rs')]
    if path.stem in ('owner', 'baseline_owner'):
        extra.append(Path('oracle/owner_fast.c'))
    extra += [Path('oracle', name+'.py') for name in
              ('sweep','fixed','groups','check','test_entries','replay','seams','base_snapshot')]
    return {**parts, **{str(p): fixed.sha(p.read_bytes()) for p in extra}}


def commands(path):
    # kmutate starts both commands in the copied grid. Keep the working
    # directory selected by kmutate, even if the environment file changes it.
    args = ['kmutate', str(path), '--root', '.', '--seed', '1', '--max', '40', '--jobs', '2']
    for flag in ('fast', 'run'):
        cmd = ('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; '
               'export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi; cd "$KMUTATE_ROOT" && ')
        cmd += shlex.join(['python3','oracle/sweep.py',flag,str(path)])
        args += ['--'+flag,cmd]
    return args


def owner_fast(path, check):
    names = path.stem == 'owner'
    work = check.work
    code = check.source()+path.read_text() if names else seams.baseline_source()
    owner = 'GdNames' if names else 'GdBaselineMap'
    src = work/'owner.lsrk'
    src.write_text(code)
    check.run(check.laser, 'build', src, '--owner', owner, '--lean', '--emit-abi', work)
    # Resolve the owner ABI emitted for this copy, including method indices.
    rust = (work/'owner.rs').read_text()
    prefix, = re.findall(r'link_name = "(laser_host_\w+_)method0"',rust)
    definitions = [f'#define HOST(f) {prefix}##f']
    if names:
        definitions.append('#define CHECK_NAMES')
    for op in (['split','query'] if names else ['lookup','insert']):
        body = rust.split('pub fn r#'+op+'(',1)[1].split('\n    }',1)[0]
        number, = re.findall(r'\b(method\d+)\(',body)
        definitions.append('#define '+op.upper()+' '+prefix+number)
    main = work/'main.c'
    main.write_text('\n'.join(definitions)+'\n'+Path('oracle/owner_fast.c').read_text())
    check.run('clang','-std=c11','-O0','-ffp-contract=off',main,'-lm','-o',work/'owner')
    check.run(work/'owner')


def fast(path):
    import check
    if path.stem in ('owner', 'baseline_owner'):
        return owner_fast(path, check)
    if path.parent.name == 'names':
        from recheck import replay_source
        text = replay_source('names')
        # Leave all calls in the whole stage. Select witnesses for this file.
        keys = dict(identifier='identifiers', area='areas_give|area_descriptor|bounds_limit',
                    template='repeated_names|repeat_names_reject', debug='debug_order',
                    table='coincident_names|duplicate_names|merge', edge='duplicate_names|areas_give',
                    resolve='resolve_pair|span_limits|duplicate_names', query='resolve_pair|seed_0')
        pattern = keys[path.stem]
    else:
        pattern = '.*'
        if path.stem == 'walk':
            text = seams.walk_source()+'\n'+Path('shared/walk_test.lsrk').read_text()
        elif path.stem == 'lookup':
            text = '\n'.join([seams.placement_core(), seams.coverage_source(),
                              Path('shared/lookup_test.lsrk').read_text()])
        else:
            text = path.read_text()+'\n'+seams.body(path.with_name(path.stem+'_test.lsrk'))
    names = [n for n in re.findall(r'^pub fn (test_gd_\w+)\(', text, re.M) if re.search(pattern,n)]
    assert names, path
    # The entry stops on the first wrong result. No Cargo or Rust harness.
    text = text.replace('pub fn test_gd_', 'fn test_gd_').replace('@export_abi\n','')
    text += '\npub fn gd_quick() -> u32:\n\tfacets fuel\n'
    text += ''.join(f'\tif not {n}(): return 0\n' for n in names)
    src = check.work/'fast.lsrk'
    src.write_text(text+'\treturn 1\n')
    assert check.run(check.laser,'run',src,'--entry','gd_quick').strip() == '1', path


def whole(path):
    import check
    if path.parent.name == 'names':
        from recheck import main
        return main('owner' if path.stem == 'owner' else 'names')
    dispatch = dict(coverage=seams.probe,lookup=seams.probe,walk=seams.walk_tests,
                    baseline=seams.baseline_tests,baseline_owner=seams.owner_mutation)
    dispatch[path.stem](check.run,check.laser,check.work,Path('shared'),wasm=False)


def key(path):
    return dict(compiler=os.environ.get('GRID_COMPILER_COMMIT') or os.environ['K_PIN'],
                inputs=inputs(path), args=commands(path))


def triggers(path):
    """Only new local code or cases warrant a sweep for this target."""
    if path.parent.name == 'names':
        cases = ['oracle/vectors.tsv', 'oracle/private.lsrk']
        if path.stem == 'owner':
            cases += ['oracle/owner.rs', 'oracle/stress.rs', 'oracle/probe.rs', 'oracle/owner_fast.c']
    elif path.stem == 'baseline_owner':
        cases = ['oracle/baseline_probe.rs', 'oracle/owner_fast.c']
    else:
        cases = ['shared/'+path.stem+'_test.lsrk']
        if path.stem != 'lookup':
            cases.append('shared/'+dict(coverage='refusals',walk='walk_refusal',
                                        baseline='baseline_refusals')[path.stem]+'.lsrk')
    return {str(p): fixed.sha(p.read_bytes()) for p in [path, *map(Path, cases)]}


def checked_rows(text, path, *, pending=False):
    rows = list(csv.DictReader(io.StringIO(text), delimiter='\t'))
    if not 1 <= len(rows) <= 40:
        raise ValueError(f'{path}: invalid fault count')
    source = path.read_text().splitlines()
    for row in rows:
        if Path(row['file']) not in (path, Path(path.name)) or row['result'] not in ('refused','SURVIVED'):
            raise ValueError(f'{path}: unexpected result {row}')
        row['file'] = str(path)
        if not 1 <= int(row['line']) <= len(source) or source[int(row['line'])-1].strip() != row['source'].strip():
            raise ValueError(f'{path}: sampled line does not match this checkout')
    if not pending:
        def edit(r):
            return tuple(r[k] for k in ('file','line','was','became'))
        with open('mutation-survivors.tsv') as f:
            reasons = Counter(edit(r) for r in csv.DictReader(f, delimiter='\t') if r['reason'].strip())
        missing = Counter(edit(r) for r in rows if r['result'] == 'SURVIVED') - reasons
        if missing:
            raise ValueError(f'Add a refusing vector or document equivalence in mutation-survivors.tsv: {missing}')
    return rows


def validate(path, entry):
    if entry['triggers'] != triggers(path):
        raise ValueError(f'{path}: changed K or vectors, run python3 oracle/sweep.py sample {path}')
    if set(entry) == {'triggers'}:
        return []  # Baseline for change detection only. No new evidence.
    if entry['key'] != key(path) or fixed.sha(entry['report'].encode()) != entry['sha256']:
        raise ValueError(f'{path}: stale or damaged sweep evidence')
    return checked_rows(entry['report'], path)


def verify():
    entries = json.loads(index.read_text())
    assert set(entries) == set(map(str, files()))
    fresh = [r for p in files() for r in validate(p, entries[str(p)])]
    print('Lead sweep inputs checked', len(entries), 'current sampled edits', len(fresh),
          'refused', sum(r['result'] == 'refused' for r in fresh))
    return fresh


def sample(path):
    entries = json.loads(index.read_text())
    prior = entries.get(str(path), {})
    local = triggers(path)
    current = key(path)
    if prior.get('triggers') == local:
        if 'key' in prior and prior['key'] != current:
            # Invalidate a stale measurement without sweeping an unedited file.
            entries[str(path)] = dict(triggers=local)
            index.write_text(json.dumps(entries, indent=2)+'\n')
            print('Retired stale result, local inputs unchanged:', path)
        else:
            validate(path, prior)
            print('Inputs unchanged, no sweep:', path)
        return
    directory = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'], prefix='grid-sweep-'))
    report = directory/'edits.tsv'
    print('Saving fault outcomes under', directory, flush=True)
    proc = subprocess.run(commands(path)+['--out',str(report)])
    text = report.read_text()
    rows = checked_rows(text, path, pending=True)
    if proc.returncode != int(any(r['result'] == 'SURVIVED' for r in rows)):
        raise RuntimeError(f'Unexpected kmutate exit status {proc.returncode}')
    assert current == key(path) and local == triggers(path), 'inputs changed during sweep'
    entries[str(path)] = dict(triggers=local, key=current, report=text, sha256=fixed.sha(text.encode()))
    index.write_text(json.dumps(entries, indent=2)+'\n')
    validate(path, entries[str(path)])


if __name__ == '__main__':
    mode, filename = sys.argv[1:]
    target = Path(filename)
    if target not in files():
        raise SystemExit('Expected one production path in names/ or shared/')
    {'fast':fast, 'run':whole, 'sample':sample}[mode](target)
