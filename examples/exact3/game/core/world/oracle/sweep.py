"""Reuse a completed fixed-vector fault run only for its exact inputs."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile


def digest(path):
    with path.open('rb') as stream:
        sha = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            sha.update(block)
        return sha.hexdigest()


def encode(record):
    return json.dumps(record, sort_keys=True, indent=2).encode() + b'\n'


def inputs(script, files):
    # The generated test or replay is the entire single-file K program.
    # This includes the actual vendored and shared code used by the edits.
    root = Path(__file__).resolve().parents[1]
    result = {}
    for file in [script, Path(__file__), *files]:
        if file.is_absolute():
            name = 'world/' + str(file.resolve().relative_to(root))
        else:
            name = 'build/' + str(file)
        if file.suffix == '.lsrk' and re.search(r'^from "', file.read_text(), re.M):
            raise ValueError(f'Unexpected sibling imports in {file}')
        result[name] = digest(file)
    if not any(f.suffix == '.lsrk' for f in files):
        raise ValueError('Missing fixed-vector K source')
    return result


def verify(lines):
    if not lines or any(not re.fullmatch(r'rejected [^\s]+', line) for line in lines):
        raise ValueError('Missing or invalid refusal record')


def main():
    split = sys.argv.index('--')
    script = Path(sys.argv[1]).resolve()
    args = sys.argv[2:split]
    files = [Path(arg) for arg in sys.argv[split+1:]]
    if 'GC_WORLD_RUN' not in os.environ:
        # An individual oracle can still run outside the pinned group
        # harness. It has no recorded compiler pair to verify or reuse.
        subprocess.run([sys.executable, script, *args], check=True)
        return
    build = Path(os.environ['GC_WORLD_RUN'])
    material = dict(pin=(build/'compiler-pin').read_text().strip(),
                    tools=(build/'compiler-pair').read_text().splitlines(),
                    inputs=inputs(script, files), arguments=args)
    if not material['pin'] or len(material['tools']) != 2:
        raise ValueError('Missing compiler identity')
    key = hashlib.sha256(encode(material)).hexdigest()
    directory = Path(os.environ['LASER_CACHE_DIR'])/'core-world-sweeps'
    directory.mkdir(exist_ok=True)
    receipt = directory/(key+'.json')
    if receipt.exists() and os.environ.get('GC_WORLD_RESWEEP') != '1':
        record = json.loads(receipt.read_bytes())
        if record['material'] != material or record['sha256'] != hashlib.sha256(encode(
                [material, record['refused']])).hexdigest():
            raise ValueError(f'Invalid World sweep record {receipt}')
        verify(record['refused'])
        print(f'Verified {len(record["refused"])} archived refusals from {receipt}', file=sys.stderr)
        print(*record['refused'], sep='\n')
    else:
        # Keep each script's own comparison and exit status. Never record
        # an interrupted run, compiler error or unexpected diagnostic.
        lines = []
        with subprocess.Popen([sys.executable, script, *args], stdout=subprocess.PIPE,
                              text=True) as child:
            for line in child.stdout:
                print(line, end='', flush=True)
                lines.append(line.rstrip('\n'))
        if child.returncode:
            raise SystemExit(child.returncode)
        verify(lines)
        if inputs(script, files) != material['inputs']:
            raise ValueError('World sweep inputs changed during replay')
        tools = [Path(shutil.which(os.environ[name])) for name in ['LASER', 'LASER_LEAN_CHECK']]
        if [digest(tool) for tool in tools] != material['tools']:
            raise ValueError('Compiler changed during World fault replay')
        record = dict(material=material, refused=lines,
                      sha256=hashlib.sha256(encode([material, lines])).hexdigest())
        with tempfile.NamedTemporaryFile(dir=directory, delete=False) as out:
            out.write(encode(record))
        Path(out.name).replace(receipt)
    # Keep a copy with the build for inspection after cache cleanup.
    target = build/'sweeps'
    target.mkdir(exist_ok=True)
    (target/receipt.name).write_bytes(encode(record))


if __name__ == '__main__':
    main()
