"""Reproduce the geometry vectors and run the pinned integration target."""
import fcntl
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import traceback
import collect
import clearance
import grouped
import layout
import audit
import inspector
import plan_cases
import replay

home = Path.cwd()
sys.path.insert(0, str(home.parent / 'oracle'))
os.chdir(home.parent)
try:
    import check as c
finally:
    os.chdir(home)

work = c.scratch
stock = work / 'stock'
# The parent uses core-engine/stock for immutable rustc input paths.
# These feature and adapter builds rewrite a dependency at the same path.
target = work / 'target'
env = dict(os.environ, CARGO_TARGET_DIR=str(target), RUST_TEST_THREADS='2', LEAN_NUM_THREADS='2')
configs = {'portable': [], 'native': ['exact_native', 'exact_typography', 'exact_canvas_images']}


def select(flags):
    return dict(env, RUSTFLAGS=' '.join('--cfg ' + value for value in flags)) if flags else env


def exercise(tree, config, flags, adapted, expected):
    label = ('adapted-' if adapted else 'original-') + config
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--features', 'development', '--test', 'layout_env_1245']
    log = work / (label + '-target.log')
    print(label, *command, flush=True)
    with log.open('w') as stream:
        run = subprocess.run(command, cwd=tree, env=select(flags), stdout=stream, stderr=subprocess.STDOUT)
    output = log.read_text()
    result = dict(exit=run.returncode, command=' '.join(command), cfg=flags)
    c.report['integration'][label] = result
    if run.returncode:
        result['error'] = output[-3000:]
        raise RuntimeError(result['error'])
    names = re.findall(r'^test (\S+) \.\.\. ok$', output, re.M)
    assert len(set(names)) == len(names) and set(expected) <= set(names), sorted(set(expected)-set(names))
    result.update(passed=len(names), assigned=len(expected))
    return sorted(names)


def install(tree):
    script = """import sys
from pathlib import Path
sys.path.insert(0, 'oracle')
from adapter.install import install
install(*map(Path,sys.argv[1:]))
"""
    subprocess.run([sys.executable, '-B', '-c', script, c.rust, tree, c.abi], cwd='../viewport', check=True)
    env['VIEWPORT_ABI'] = str(c.abi)


def main():
    c.check_pins()
    c.report['rustc'] = c.run('rustc', '--version', cwd=c.rust).strip()
    assert c.report['rustc'].startswith('rustc 1.100.1 ')
    c.report.update(mode='geometry', integration={}, capture={})
    c.report['compiler_sha256'] = c.compiler_hash()
    roster = collect.cases(c.rust / 'engine/core-engine/tests')
    collect.copy(c.rust, stock)
    diagnostics = work / 'clearance.jsonl'
    print('Capturing route clearance diagnostics', flush=True)
    observed = clearance.capture(stock, diagnostics, select([]))
    c.report['capture']['clearance'] = observed
    padding = work / 'grouped.jsonl'
    print('Capturing grouped class origins and shorthand errors', flush=True)
    c.report['capture']['grouped'] = grouped.capture(stock, padding, select([]))
    lengths = work / 'layout.jsonl'
    print('Capturing layout operations and keyboard placement', flush=True)
    c.report['capture']['layout'] = layout.capture(stock, lengths, select([]))
    plans = work / 'inspector.jsonl'
    print('Capturing route sources and inspector plans', flush=True)
    c.report['capture']['inspector'] = inspector.capture(stock, plans, select([]))
    traces = []
    baseline = {}
    for config, flags in configs.items():
        trace = work / (config + '.tsv')
        print('Capturing', config, flush=True)
        record = collect.capture(stock, trace, select(flags), flags)
        c.report['capture'][config] = record
        baseline[config] = exercise(stock, config, flags, False, record['cases'])
        traces.append(trace)
    c.build('viewport', replay.kernel())
    replayed = replay.run(work, traces)
    assert set(replayed['cases']) == set(roster) - set(collect.DEPENDENCIES)
    c.report['rungs'][2] = {'viewport': replayed, 'clearance': clearance.run(work, diagnostics)}
    c.report['rungs'][2]['layout'] = layout.run(work, lengths)
    c.report['rungs'][2]['inspector_routes'] = inspector.run(work, plans)
    c.report['rungs'][2]['inspector_plans'] = plan_cases.run(work, plans)
    c.report['rungs'][2]['grouped'] = grouped.run(work, padding)
    pending = dict(collect.DEPENDENCIES)
    assert pending.pop(c.report['capture']['grouped']['case']) == 'contract::compile_path_source_mapped'
    for name in c.report['capture']['inspector']['cases']:
        del pending[name]
    for name in layout.CASES:
        del pending[name]
    assert pending.pop(observed['case']) == 'contract::compile'
    c.report['pending_dependencies'] = pending
    install(stock)
    for config, flags in configs.items():
        assigned = c.report['capture'][config]['cases']
        assert exercise(stock, config, flags, True, assigned) == baseline[config]
        trace = work / ('adapted-' + config + '.tsv')
        record = collect.capture(stock, trace, select(flags), flags)
        assert trace.read_bytes() == (work / (config + '.tsv')).read_bytes(), config
        c.report['integration']['adapted-' + config]['compared'] = record['rows']
    for trace in [*traces, diagnostics, lengths, plans, padding]:
        assert trace.read_bytes() == (home / 'oracle' / trace.name).read_bytes(), trace.name
    c.check_pins()
    c.report['mutations'] = audit.check()
    c.report['replayed_files'] = sorted({file for file, _ in roster.values()} -
                                        {roster[name][0] for name in pending})
    c.report['passed'] = True


if __name__ == '__main__':
    target.mkdir(exist_ok=True, parents=True)
    with (target / 'geometry.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            main()
        except Exception:
            c.report['error'] = traceback.format_exc()[-3000:]
            raise
        finally:
            (home / 'evidence.json').write_text(json.dumps(c.report, indent=2) + '\n')
