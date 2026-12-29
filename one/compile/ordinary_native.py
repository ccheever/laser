"""Descriptive native impact on the unchanged real function, after timed edits."""
import hashlib
import json
import os
from pathlib import Path
import random
import re
import statistics
import subprocess as sp
import sys
import tempfile
import traceback

from ordinary_edits import PROFILES, diagnostics, executable, private_root, require
from ordinary_env import clean_environment
from ordinary_validation import new_product


def main():
    os.umask(0o077)
    source, trial, output = [Path(x).resolve() for x in sys.argv[1:4]]
    require(not output.exists(), 'native metadata output must be new')
    folder = trial / 'native-impact-evidence'
    private_root(folder)
    entry = trial / 'input/ibex.lsr'
    (trial / 'input/digits.lsr').write_text((source / 'digits.lsr').read_text())
    env = clean_environment()
    env.pop('LASER_UNITS', None)
    temporary = folder / 'private-tmp'
    temporary.mkdir(mode=0o700)
    env['TMPDIR'] = str(temporary)
    libraries, sizes, answers, memory = [], {}, {}, {}
    initial_load = list(os.getloadavg())
    for mode in ('bytecode', 'small', 'single'):
        obj, lib = folder / (mode + '.o'), folder / (mode + '.dylib')
        with tempfile.TemporaryDirectory(prefix='empty-', dir=folder) as empty:
            require(not list(Path(empty).iterdir()), 'native reference cache was not empty')
            child = dict(env, LASER_CACHE=empty)
            if PROFILES[mode]:
                child['LASER_UNITS'] = PROFILES[mode]
            command = ['/usr/bin/time', '-l', sys.executable, '-B', trial / 'r/laser.py', 'build', entry, '--parts', '--jobs', '2', '-o', obj]
            done, blob = new_product(obj, lambda: sp.run(command, env=child, capture_output=True), lambda data: diagnostics(folder, data))
            require(b'Clang itself broke' not in done.stderr, 'native reference used reduced optimization')
            peak = re.search(rb'(\d+)\s+maximum resident set size', done.stderr)
            memory[mode] = int(peak[1]) if peak else None
        done = sp.run(['clang', '-dynamiclib', obj, trial / 'unreached.c', '-o', lib], env=env, capture_output=True)
        diagnostics(folder, done.stdout + done.stderr)
        require(done.returncode == 0, 'unchanged native link failed')
        sizes[mode] = {'object_bytes': len(blob), 'executable_bytes': len(executable(blob)), 'object_sha256': hashlib.sha256(blob).hexdigest()}
        done = sp.run([sys.executable, '-B', Path(__file__).with_name('ordinary_probe.py'), lib], env=env, capture_output=True, timeout=15)
        diagnostics(folder, done.stderr)
        require(done.returncode == 0 and done.stdout.startswith(b'native-ready\n') and len(done.stdout.splitlines()) == 19, 'unchanged native corpus did not complete')
        answers[mode] = done.stdout
        libraries.append(lib)
    require(all(x == answers['bytecode'] for x in answers.values()), 'unchanged native answers differ')
    binary = folder / 'native-impact'
    done = sp.run(['clang', '-O3', Path(__file__).with_name('native_impact.c'), '-o', binary], env=env, capture_output=True)
    diagnostics(folder, done.stdout + done.stderr)
    require(done.returncode == 0, 'native harness build failed')
    done = sp.run([binary, libraries[0], libraries[0], libraries[1], libraries[2]], env=env, capture_output=True, text=True, timeout=60)
    diagnostics(folder, done.stderr.encode())
    require(done.returncode == 0, 'native throughput answer mismatch')
    rows = [list(map(int, line.split(','))) for line in done.stdout.splitlines()]
    require(len(rows) == 96, 'incomplete native throughput run')
    grouped = [[next(r[2] for r in rows if r[0] == i and r[1] == k) for k in range(4)] for i in range(24)]
    rng = random.Random(123)
    summary = {}
    for k, name in enumerate(('ordinary', 'ordinary_repeat', 'small', 'single')):
        def delta(sample):
            return 100 * (statistics.median(r[k] for r in sample) / statistics.median(r[0] for r in sample) - 1)
        blocks = [grouped[i:i + 6] for i in range(0, len(grouped), 6)]
        draws = sorted(delta([r for b in rng.choices(blocks, k=len(blocks)) for r in b]) for _ in range(5000))
        times = sorted(r[k] / 20000 for r in grouped)
        summary[name] = {'median_ns_per_call': statistics.median(times), 'p90_ns_per_call': times[21], 'maximum_ns_per_call': max(times), 'descriptive_block_change_percent': [delta(grouped), draws[124], draws[4874]]}
    output.write_text(json.dumps({'scope': 'unchanged real number formatter only, not whole Ibex; positive change means slower; descriptive only', 'calls_per_sample': 20000, 'rows_round_profile_ns_digest': rows, 'summary': summary, 'sizes': sizes, 'cold_build_time_tool_reported_maxrss_bytes': memory, 'memory_scope': '/usr/bin/time -l maximum resident set size, not synchronized aggregate memory', 'native_inputs_matched': 18, 'initial_load_average': initial_load, 'final_load_average': list(os.getloadavg())}, indent=2) + '\n')
    print(json.dumps(summary))


if __name__ == '__main__':
    try:
        main()
    except Exception:
        if len(sys.argv) > 2 and Path(sys.argv[2]).is_dir():
            diagnostics(Path(sys.argv[2]), traceback.format_exc().encode())
        print('Native impact experiment failed; keep private diagnostics and make no runtime claim.', file=sys.stderr)
        raise SystemExit(1)
