"""Build the published module-schema join and apply its upstream adapter."""
from pathlib import Path
import re
import runpy
import shutil

vendor=Path(__file__).resolve().parents[2]/'vendor'
schema=vendor/'modules/schema'
adapter=schema/'oracle/adapter'


def join():
    def source(name):
        return vendor.parent/name if name.startswith('vendor/') else schema/name
    files=[source(n) for n in (schema/'oracle/order').read_text().splitlines()]
    chunks=[re.sub(r'(?m)^from .* import .*','',file.read_text()).expandtabs(2) for file in files]
    Path('cli_local.lsrk').write_text('\n'.join(chunks))


def install(src,orig):
    runpy.run_path(str(adapter/'overlay.py'))['install'](src,orig,adapter)
    for name in ('tests.rs','local/tests.rs'):
        assert (src/name).read_bytes()==(orig/name).read_bytes()
    code=(src/'local.rs').read_text()
    assert 'k::ms_interface(' in code and 'k::ms_declaration(' in code and 'k::ms_inputs' in code


def stage(source,tree):
    # The upstream overlay enables serde_json features for materializing
    # K's result rows. Keep this Cargo graph separate from the stock CLI.
    if tree.exists():
        assert (tree/'.schema-temp').is_file(), tree
        shutil.rmtree(tree)
    tree.mkdir()
    (tree/'.schema-temp').touch()
    shutil.copytree(source,tree,dirs_exist_ok=True,symlinks=True,
                    ignore=lambda p,names: ['.git','target'] if Path(p)==source else [])
    install(tree/'modules/schema/src',source/'modules/schema/src')
    assert (tree/'Cargo.lock').read_bytes()==(source/'Cargo.lock').read_bytes()


if __name__=='__main__':
    import sys
    if len(sys.argv)==1:
        join()
    elif sys.argv[1:] == ['stage']:
        import os
        stage(Path(os.environ['RUST_TREE']).resolve(),Path.cwd()/'schema-tree')
    else:
        raise SystemExit('local_schema.py [stage]')


def arguments(directory,log):
    import json
    from pathlib import Path
    root=directory.resolve()
    files=[Path(f) for line in log.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    lib=next(f for f in files if f.name.startswith('libexact_module_schema') and f.suffix=='.rlib')
    paths=sorted({root} | {p.parent for p in files})
    args=['--extern','cli_local_schema='+str(lib)]
    for path in paths:
        args.extend(['-L','dependency='+str(path)])
    return args
