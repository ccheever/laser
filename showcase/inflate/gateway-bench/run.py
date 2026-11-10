"""Sequential, interleaved incumbent runs. Refuse modified corpus or overwritten sessions."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent / '_src/a0b'
BUILD = EXT / 'build'

def command(args):
    return subprocess.check_output(list(map(str, args)), text=True, env={**os.environ, 'TMPDIR': str(BUILD)})

def main():
    split, session = sys.argv[1:]
    destination = HERE / 'recorded' / session
    if destination.exists():
        raise RuntimeError('Refusing to overwrite session')
    manifest_bytes = (HERE / 'recorded/corpus.jsonl').read_bytes()
    freeze = json.loads((HERE / 'recorded/freeze.json').read_text())
    assert hashlib.sha256(manifest_bytes).hexdigest() == freeze['manifest_sha256']
    rows = [json.loads(line) for line in manifest_bytes.splitlines()]
    for row in rows:
        for field in ['wire', 'plain', 'diagnostic']:
            if field in row:
                assert hashlib.sha256((EXT / row[field]).read_bytes()).hexdigest() == row[field + '_sha256']
    build = json.loads((HERE / 'recorded/build.json').read_text())
    for path, digest in build['sha256'].items():
        assert hashlib.sha256((EXT / path).read_bytes()).hexdigest() == digest
    env = {'session': session, 'split': split, 'start_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
           'uptime': command(['uptime']).strip(), 'uname': command(['uname', '-a']).strip(),
           'cpu': command(['sysctl', '-n', 'machdep.cpu.brand_string']).strip(),
           'manifest_sha256': freeze['manifest_sha256'], 'build_sha256': hashlib.sha256((HERE / 'recorded/build.json').read_bytes()).hexdigest()}
    destination.mkdir()
    connections = sorted({r['connection'] for r in rows if r['split'] == split})
    arms = ['zlib-ng', 'zlib-ng-adler', 'system-zlib', 'libdeflate-diagnostic',
            'fflate-node-app', 'fflate-hermes-app', 'fflate-node-whole', 'fflate-hermes-whole']
    rng = random.Random(146763)
    jobs = [(c, a) for c in connections for a in arms]
    for round_number in range(7):
        output = (destination / f'round-{round_number}.jsonl').open('x')
        rng.shuffle(jobs)
        for connection, arm in jobs:
            messages = [r for r in rows if r['connection'] == connection]
            if arm.startswith('fflate'):
                schedule = arm.rsplit('-', 1)[-1]
                script = BUILD / (connection + '-' + schedule + ('.hbc' if 'hermes' in arm else '.js'))
                args = [BUILD / 'hermes-host' if 'hermes' in arm else 'node', script]
            else:
                binary = 'zlib-ng' if arm.startswith('zlib-ng') else ('system-zlib' if arm == 'system-zlib' else 'libdeflate')
                reps = min(2048, max(64, 67108864 // sum(r['plain_bytes'] for r in messages)))
                args = [BUILD / (binary + '-bench'), EXT, BUILD / (connection + '.tsv'), reps, int(arm == 'zlib-ng-adler')]
            uptime = command(['uptime']).strip()
            result = command(args)
            records = [json.loads(line) for line in result.splitlines()]
            expected_count = sum(r['independent'] for r in messages) if arm == 'libdeflate-diagnostic' else len(messages)
            assert len(records) == expected_count, (arm, result[:1000])
            for record in records:
                row = messages[record['index']]
                record.update({k: row[k] for k in ['id', 'connection', 'split', 'cell']})
                record.update(arm=arm, round=round_number, session=session, uptime=uptime)
                output.write(json.dumps(record) + '\n')
            output.flush()
            print(session, round_number, connection, arm, flush=True)
        output.close()
    env['end_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    env['end_uptime'] = command(['uptime']).strip()
    (HERE / 'recorded' / (session + '-environment.json')).write_text(json.dumps(env, indent=2) + '\n')

if __name__ == '__main__':
    main()
