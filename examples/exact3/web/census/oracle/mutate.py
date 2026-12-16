"""Exercise the changed K with the committed vectors, using a smaller Wasm link."""
import os
from pathlib import Path
import re
import subprocess

from replay import tests


def definitions(src, names):
    return [re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*', src)[0]
            for name in names]


def closure(program):
    files = [('types',['WebSpan','WebDiagnostic','WebCensusEmission','WebRequest','WebCompletion','WebProgress']), ('text',['base_scalar','base_validate','base_compare','base_find']),
             ('number',['base_digits','base_integer'])]
    parts = []
    for stem,names in files:
        src = Path('../types.lsrk') if stem == 'types' else next(Path('vendor/base').glob('*/'+stem+'.lsrk'))
        parts.extend(definitions(src.read_text(),names))
    if 'web_plan_baked_path(' in program:
        from stage import facts_path
        parts.append(facts_path())
    if 'web_records_path(' in program:
        from stage import records_source, records_roots
        parts.append(records_source(records_roots(program),False))
    program = program.split('// Thin bridge for the Exact3 diagnostic crate.')[0]
    return '\n'.join(parts)+'\n'+re.sub(r'^from .+? import .+$','',program,flags=re.M)


if __name__ == '__main__':
    root = Path.cwd()
    os.chdir(Path(__file__).resolve().parents[1])
    src = root/'trial.lsrk'
    inputs = tests()
    src.write_text(closure('\n'.join((root/name).read_text() for name in os.environ['WEB_FILES'].split()))+'\n'+inputs)
    wasm = root/'trial.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--dev','--target=wasm32','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm,str(inputs.count('pub fn test_web_'))],timeout=90,check=True)
