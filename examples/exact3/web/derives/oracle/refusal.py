"""Inject failed pushes and failed edge insertions in a separate wasm image.

The ordinary release, its ABI and the native tests always use unmodified
sources. A short-circuited push here leaves its arena unchanged, exactly
as a refused push does. No allocation or runtime limit has to be exhausted.
"""
from pathlib import Path
import re
import os

# Line numbers are local to each file. A missing operation in a mutated
# copy removes the injection point, never the corresponding assertion.
SITES = {
    'inputs': [77,91,172],
    'selection': [133],
    'visit': [94,153],
    'graph': [33,40,41,42,43,62,73,97,113,139,159,174,210,228,229,243,244,
              255,259,268,271,278,281,305,308,310],
}
PROPAGATE = re.compile(r'\b(web_derives_(?:edge|value|join|close|writes|inputs|sorted|leaf_reads|seeds|sinks)|web_visit_writes)\(')
SITE = re.compile(r'\b(?:[a-z]+\.push|web_derives_edge)\(')


def instrument(path, changed):
    lines = (changed[path.name] if path.name in changed else path.read_text()).splitlines()
    for n, line in enumerate(lines,1):
        if n in SITES.get(path.stem, ()):
            for i, m in reversed(list(enumerate(SITE.finditer(line)))):
                end = m.end()
                nesting = 1
                while nesting:
                    nesting += int(line[end]=='(')-int(line[end]==')')
                    end += 1
                code = n if i==0 else n+1000
                line = line[:m.start()]+f'(fault!={code} and '+line[m.start():end]+')'+line[end:]
        if path.stem=='graph' and n==62:
            line=line.replace('fault!=62 and', 'fault!=62 and (fault!=1062 or i!=1) and')
        arg = 'fault: u32, ' if 'fn web_' in line else 'fault:, '
        lines[n-1]=PROPAGATE.sub(r'\1('+arg,line)
    return lines


def exercise(work,run,changed=None):
    lines=[line for path in sorted(Path('.').glob('*.lsrk')) for line in instrument(path,changed or {})]
    tests=Path('oracle/bounds.lsrk').read_text().split('pub fn test_web_derives_private_boundaries()',1)[1]
    tests=tests.replace('facets fuel','facets fuel\n\tif not web_derives_graph_guards(): return false\n\tif not web_derives_hook_guards(): return false',1)
    lines.extend(Path('oracle/private_graph.lsrk').read_text().splitlines())
    lines.extend(Path('oracle/private_hooks.lsrk').read_text().splitlines())
    path=work/'refusal.lsrk'
    path.write_text('\n'.join(sorted(lines,key=lambda s:not s.startswith('from ')))+
                    '\n@export_abi\npub fn web_private_boundaries()'+tests)
    wasm=path.with_suffix('.wasm')
    run(os.environ['LASER'],'build',path,'--dev','--lean','--target=wasm32','-o',wasm)
    return int(run('node','oracle/wasm.mjs',wasm,'refusal',timeout=30))
