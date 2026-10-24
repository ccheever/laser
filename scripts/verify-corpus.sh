#!/bin/sh
# Async only: never called by npm run check. Keep the commit and dirty marker
# beside every count; the source revision in each verdict identifies its input.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.elan/bin:$PATH"
cargo build -p laser-cli
(cd semantics && lake build && lake env lean --run Tests.lean) >&2
python3 - "$@" <<'PY'
import hashlib
import json
import pathlib
import subprocess
import sys

root = pathlib.Path.cwd()
commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
dirty = bool(subprocess.check_output(['git', 'status', '--porcelain'], text=True))
paths = [pathlib.Path(p) for p in sys.argv[1:]] if len(sys.argv) > 1 else [
    pathlib.Path('ladder/02-lexer/laser'), pathlib.Path('ladder/04-parser/laser'),
    pathlib.Path('examples/key_encoder'), pathlib.Path('ladder/00-baseline/laser'),
    *sorted(pathlib.Path('tests/conformance').rglob('*.lsr')),
    *sorted(pathlib.Path('semantics/corpus').glob('*.lsr')),
    *sorted(pathlib.Path('semantics/corpus/verify_round2').glob('*.lsr')),
    *sorted(pathlib.Path('semantics/corpus/verify_round2').glob('c*/*.lsr')),
    *sorted(p for p in pathlib.Path('semantics/corpus/verify_round2').glob('p*') if p.is_dir())]
counts = dict(embedded=0, refused=0, outside=0, equal=0, divergent=0, unknown=0, expected_unknown=0, errors=0, tests=0)
# These are negative controls for the fixed model frame bound, not equal
# programs. Pin both evaluators and the remaining comparisons; a changed
# budget, hidden divergence, or newly unknown test must fail this expectation.
frame_controls = {
    'semantics/corpus/divergence_with_unknown.lsr': (2, 1, 'passed', None),
    'semantics/corpus/finite_frame_budget.lsr': (1, 0, 'passed', None),
    'semantics/corpus/frame_budget.lsr': (1, 0, 'trap', 'E_STACK_OVERFLOW'),
}
model = hashlib.sha256()
for p in sorted([*pathlib.Path('semantics/Laser').glob('*.lean'), pathlib.Path('semantics/Laser.lean'), pathlib.Path('semantics/lean-toolchain'), pathlib.Path('semantics/lakefile.toml')]):
    model.update(str(p).encode() + b'\0' + p.read_bytes())
print(json.dumps(dict(kind='corpus', commit=commit, dirty=dirty, model_sha256=model.hexdigest(), binary_sha256=hashlib.sha256(pathlib.Path('target/debug/laser').read_bytes()).hexdigest())), flush=True)
for path in paths:
    try:
        emit = subprocess.run(['./target/debug/laser', 'lean', str(path)], capture_output=True, text=True, timeout=600)
    except (subprocess.TimeoutExpired, OSError) as error:
        counts['errors'] += 1
        print(json.dumps(dict(kind='case', path=str(path), status='error', error=str(error))), flush=True)
        continue
    if emit.returncode:
        if str(path) in frame_controls:
            counts['errors'] += 1
            print(json.dumps(dict(kind='case', path=str(path), status='error', expected='frame-budget-unknown',
                reason='negative control must embed', stdout=emit.stdout, stderr=emit.stderr)), flush=True)
            continue
        inventory = {}
        status = 'refused'
        for line in emit.stdout.splitlines():
            try:
                record = json.loads(line)
                if record.get('kind') == 'lean-refusals':
                    inventory = {k: record[k] for k in ('tests', 'embedded', 'refused', 'outside', 'scope', 'reasons') if k in record}
                    status = record.get('status', 'refused')
            except ValueError:
                pass
        if inventory.get('refused', 0) > 0:
            status = 'refused'
        counts[status] += 1
        print(json.dumps(dict(kind='case', path=str(path), status=status, reason=emit.stdout.strip(), inventory=inventory)), flush=True)
        continue
    counts['embedded'] += 1
    try:
        run = subprocess.run(['./target/debug/laser', 'verify', str(path)], capture_output=True, text=True, timeout=600)
    except (subprocess.TimeoutExpired, OSError) as error:
        counts['errors'] += 1
        print(json.dumps(dict(kind='case', path=str(path), status='error', error=str(error))), flush=True)
        continue
    try:
        records = [json.loads(line) for line in run.stdout.splitlines()]
        verdict = next(r for r in records if r.get('kind') == 'verify')
        status = 'divergent' if verdict['divergent'] > 0 else verdict['status']
        expected = frame_controls.get(str(path))
        if expected is not None:
            size, equal, pilot_status, pilot_code = expected
            control_passed = (
                status == 'unknown' and verdict['count'] == size and
                verdict['equal'] == equal and verdict['unknown'] == 1 and
                verdict['divergent'] == 0 and verdict['index'] == 0 and
                verdict['lean']['status'] == 'unknown' and
                verdict['lean']['code'] == 'function frame budget exhausted' and
                verdict['pilot']['status'] == pilot_status and verdict['pilot']['code'] == pilot_code
            )
            counts['expected_unknown' if control_passed else 'errors'] += 1
            print(json.dumps(dict(kind='case', path=str(path), expected='frame-budget-unknown', control_passed=control_passed,
                **{k:v for k,v in verdict.items() if k != 'kind'})), flush=True)
        else:
            counts[status] += 1
            if status == 'equal':
                counts['tests'] += verdict['count']
            print(json.dumps(dict(kind='case', path=str(path), **{k:v for k,v in verdict.items() if k != 'kind'})), flush=True)
    except (ValueError, StopIteration, KeyError):
        counts['errors'] += 1
        print(json.dumps(dict(kind='case', path=str(path), status='error', stdout=run.stdout, stderr=run.stderr)), flush=True)
print(json.dumps(dict(kind='corpus-summary', commit=commit, dirty=dirty, **counts)), flush=True)
sys.exit(bool(counts['divergent'] or counts['unknown'] or counts['errors']))
PY
