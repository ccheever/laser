"""Re-run the committed vectors against a single kmutate copy."""
import os
from pathlib import Path
import re
import subprocess


def definition(source, name):
    return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*', source)[0]


def closure(src, replay):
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
    return '\n'.join(definitions)+'\n'+replay


if __name__ == '__main__':
    root = Path.cwd()
    os.chdir(Path(__file__).resolve().parents[1])
    path = root/'mutated.lsrk'
    src = '\n'.join((root/name).read_text() for name in ['route_embed.lsrk', 'windows.lsrk'])
    joined = closure(src, Path('oracle/replay.lsrk').read_text())
    path.write_text(joined)
    wasm = root/'mutated.wasm'
    subprocess.run([os.environ['LASER'], 'build', path, '--release', '--lean',
                    '--target=wasm32', '-o', wasm], check=True)
    subprocess.run(['node', 'oracle/wasm.mjs', wasm, str(joined.count('pub fn test_web_'))],
                   check=True, timeout=8)
