import os, shutil, re, subprocess
from pathlib import Path

def harvest(work,tree):
    tests=tree/'contract/cli/tests'
    code=Path('oracle/harvest.rs').read_text().replace('mod view;', '#[path="emit_view/view.rs"] mod view;')
    (tests/'emit_view').mkdir(exist_ok=True)
    shutil.copyfile('oracle/adapter/view.rs',tests/'emit_view/view.rs')
    shutil.copyfile('oracle/adapter/errors.rs',tests/'emit_view/errors.rs')
    for n in ('typescript','rust_shapes'):
        source=(tests/f'it/{n}.rs').read_text()
        capture=re.sub(r'(?m)^(?!//!)(?=\S)', 'use crate as contract;\n',source,count=1)
        (tests/f'it/capture_{n}.rs').write_text(capture)
        code+=f'\n#[path="it/capture_{n}.rs"] mod {n};\n'
    (tests/'emit_capture.rs').write_text(code)
    path=work/'cases.jsonl'
    path.unlink(missing_ok=True)
    os.environ['CAPTURE']=str(path)
    os.environ['CARGO_TARGET_DIR']=str(tree/'target')
    os.environ['TMPDIR']=str(work.parent/'fixtures')
    subprocess.run(['cargo','test','--offline','--locked','-p','contract','--test','emit_capture','--','--test-threads=1'],cwd=tree,check=True)
    return path

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).parent/'emit'
    harvest(work,work/'tree')
