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
    *sorted(pathlib.Path('semantics/corpus').glob('*.lsr'))]
counts = dict(embedded=0, refused=0, outside=0, equal=0, divergent=0, unknown=0, errors=0, tests=0)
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
