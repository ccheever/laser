"""Link against exactly the artifacts of this cargo invocation on either host."""
import json
from pathlib import Path
import subprocess
import sys

dirs = set()
core = {}
with Path(sys.argv[1]).open() as stream:
    for line in stream:
        if not line.startswith('{'):
            continue
        entry = json.loads(line)
        if entry.get('reason') != 'compiler-artifact':
            continue
        for file in entry['filenames']:
            path = Path(file)
            dirs.add(path.parent)
            if path.name.startswith('libexact_game_core') and path.suffix == '.rlib':
                core[path] = entry['profile']
(library, profile), = core.items()
flags = [
    '-C', 'opt-level=' + str(profile['opt_level']),
    '-C', 'debug-assertions=' + ('yes' if profile['debug_assertions'] else 'no'),
    '-C', 'overflow-checks=yes',
    '-C', 'codegen-units=1',
]
subprocess.run(['rustc', '--edition', '2021', *flags, '--extern', 'exact_game_core=' + str(library),
                *['-Ldependency=' + str(d) for d in sorted(dirs)], *sys.argv[2:]], check=True)
