"""Turn `cargo build --message-format=json` output into rustc link arguments.

cargo 1.100.1 makes no target/<profile>/deps directory, so the oracle links
the libraries cargo reports it built (WORKAROUNDS R1) and nothing else.
Usage: linkargs.py BUILD.json OUT.args CRATE [CRATE...]
"""
import json, pathlib, sys

build, out, crates = sys.argv[1], sys.argv[2], sys.argv[3:]
dirs, externs = [], {}
for line in pathlib.Path(build).read_text().splitlines():
    if not line.startswith('{'):
        continue
    msg = json.loads(line)
    if msg.get('reason') != 'compiler-artifact':
        continue
    target = msg.get('target') or {}
    name = target.get('name', '').replace('-', '_')
    for f in msg.get('filenames') or []:
        if not f.endswith(('.rlib', '.rmeta')):
            continue
        d = str(pathlib.Path(f).parent)
        if d not in dirs:
            dirs.append(d)
        if name in crates and f.endswith('.rlib'):
            externs[name] = f
missing = [c for c in crates if c not in externs]
assert not missing, f'cargo reported no rlib for {missing}'
args = []
for d in dirs:
    args += ['-L', 'dependency=' + d]
for k in crates:
    args += ['--extern', f'{k}={externs[k]}']
pathlib.Path(out).write_text('\n'.join(args) + '\n')
