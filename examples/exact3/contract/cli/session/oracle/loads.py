"""Exercise the two independently live traversal sequences from F1."""
import json
import subprocess
import sys


def prepare(root, work, rust, compile_rs):
    sys.path.insert(0,str(root/'oracle/adapter'))
    try:
        import build
        original=rust/'contract/cli/src/cache.rs'
        staged=work/'load_adapter.rs'
        staged.write_text(build.adapt('cache.rs',original.read_text()))
        (work/'load_modules.rs').write_text(
            f'#[path={json.dumps(str(original))}] mod original;\n'
            f'#[path={json.dumps(str(staged))}] mod adapted;\n')
    finally:
        sys.path.pop(0)
    compile_rs('loads','-L','.','-lstatic=session')


def compare(root,work,rust,compile_rs,run,report):
    prepare(root,work,rust,compile_rs)
    for name in ('wrong','panic','clear','switch'):
        output=run(2,'load_'+name,['./loads',name])
        report['rungs']['2'][-1]['matching_reads']=int(output.split()[1])
