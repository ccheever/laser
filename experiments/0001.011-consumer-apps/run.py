#!/usr/bin/env python3
"""Run the bounded consumer probes and preserve their execution provenance."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time


def source_hashes(root):
    result = {}
    for path in sorted(root.rglob('*')):
        rel = path.relative_to(root)
        if (not path.is_file() or any(part.startswith(('raw', '.')) for part in rel.parts)
                or any(part in ('__pycache__', 'target') for part in rel.parts)
                or path.suffix not in ('.py', '.ts', '.mjs', '.rs', '.json', '.md')):
            continue
        result[str(rel)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--only', default='data,lifecycle,pipeline')
    parser.add_argument('--node', default='node')
    parser.add_argument('--tsc', type=Path)
    parser.add_argument('--rustc', default='rustc')
    args = parser.parse_args()
    root = Path(__file__).resolve().parent
    out = args.out.resolve()
    lanes = args.only.split(',')
    if any(lane not in ('data', 'lifecycle', 'pipeline') for lane in lanes):
        parser.error('unknown lane')
    if 'data' in lanes and args.tsc is None:
        parser.error('--tsc is required for data')
    out.mkdir(parents=True, exist_ok=False)
    metadata = {
        'started_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'host': platform.node(), 'platform': platform.platform(),
        'python': sys.version, 'logical_cpus': os.cpu_count(),
        'load_before': list(os.getloadavg()), 'runner_pid': os.getpid(),
        'source_hashes': source_hashes(root), 'commands': [], 'lanes': [],
    }

    def save():
        (out / 'metadata.json').write_text(json.dumps(metadata, indent=2) + '\n')

    def execute(command, name):
        started = time.perf_counter()
        with (out / (name + '.log')).open('w') as log:
            process = subprocess.Popen(command, cwd=root, stdout=log, stderr=subprocess.STDOUT)
            record = {'name': name, 'command': command, 'pid': process.pid}
            metadata['commands'].append(record)
            save()
            record['exit'] = process.wait()
        record['seconds'] = time.perf_counter() - started
        save()
        return record

    execute([args.node, '--version'], 'node-version')
    if 'data' in lanes:
        execute([args.node, str(args.tsc.resolve()), '--version'], 'typescript-version')
    if 'pipeline' in lanes:
        execute([args.rustc, '--version', '--verbose'], 'rust-version')
    for lane in lanes:
        destination = out / lane
        if lane == 'data':
            command = [args.node, 'data/run.mjs', '--out', str(destination),
                       '--tsc', str(args.tsc.resolve())]
        elif lane == 'lifecycle':
            command = [args.node, 'lifecycle/run.mjs', '--out', str(destination)]
        else:
            command = [sys.executable, 'pipeline/run.py', '--out', str(destination),
                       '--rustc', args.rustc]
        record = execute(command, lane)
        metadata['lanes'].append({'lane': lane, 'exit': record['exit']})
        print(json.dumps({'lane': lane, 'exit': record['exit'], 'seconds': record['seconds']}), flush=True)
    metadata['load_after'] = list(os.getloadavg())
    metadata['sources_unchanged'] = source_hashes(root) == metadata['source_hashes']
    metadata['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    metadata['passed'] = (metadata['sources_unchanged']
                          and all(record['exit'] == 0 for record in metadata['commands']))
    save()
    return 0 if metadata['passed'] else 1


if __name__ == '__main__':
    sys.exit(main())
