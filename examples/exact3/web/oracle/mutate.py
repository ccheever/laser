"""Re-run the committed vectors against a single kmutate copy."""
import json
import os
from pathlib import Path
import re
import subprocess
from vectors import cases


def definition(source, name):
    return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*', source)[0]


def closure(src):
    # Compile only the unchanged definitions used by these entry points for the
    # per-fault rebuild. The main run compiles the full sibling module graph.
    deps = {'types': ['WebHistoryMode', 'WebEmbedBuild'],
            'text': ['base_scalar', 'base_validate'],
            'json': ['BASE_JSON_HEX', 'base_escape', 'base_quote']}
    definitions = []
    for module, names in deps.items():
        path = Path('types.lsrk') if module == 'types' else next(Path('vendor/base').glob('*/'+module+'.lsrk'))
        definitions.extend(definition(path.read_text(), n) for n in names)
    definitions.append(re.sub(r'^from .+? import .+$', '', src, flags=re.M))
    return '\n'.join(definitions)+'\n'+cases()


if __name__ == '__main__':
    root = Path.cwd()
    os.chdir(Path(__file__).resolve().parents[1])
    path = root/'mutated.lsrk'
    path.write_text(closure((root/'route_embed.lsrk').read_text()))
    p = subprocess.run([os.environ['LASER'], 'test', path, '--json'], text=True, capture_output=True)
    if p.returncode:
        print(p.stdout[-500:], p.stderr[-500:])
        raise SystemExit(1)
    result = json.loads(p.stdout)
    assert result['ok'] and result['passed'] == cases().count('pub fn test_')
