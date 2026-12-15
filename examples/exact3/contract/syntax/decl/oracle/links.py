"""Get both direct libraries and transitive search paths from this Cargo run."""
import json
from pathlib import Path
from shlex import quote

libraries = {}
for line in Path('artifacts.json').read_text().splitlines():
    msg = json.loads(line)
    if msg['reason'] == 'compiler-artifact':
        for name in msg['filenames']:
            if name.endswith('.rlib'):
                libraries[msg['target']['name']] = Path(name)
for var, crate in [('motion','exact_motion'), ('syntax','contract_syntax')]:
    print(f'{var}={quote(str(libraries[crate]))}')
print('deps=(')
for parent in sorted({path.parent for path in libraries.values()}):
    print('-L',quote('dependency='+str(parent)))
print(')')
