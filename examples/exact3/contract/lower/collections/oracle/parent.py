"""Reconcile the collections API with the lead's flat lowerer before import_records."""
from pathlib import Path
import runpy
import shutil
import sys

here = Path(__file__).resolve().parent


def parent(source, work):
    from cli import declarations, normalized
    join = runpy.run_path(str(here/'linked.py'))['parent']
    header, body = join(source, work).split('\n', 1)
    module, symbols = header.split(' import ')
    _, local = declarations(body)
    _, api = declarations((work/'api.lsrk').read_text().expandtabs(2))
    names = symbols.split(', ')
    # The params group keeps these two kernel operations under their
    # published names but prefixes private helpers in its flat bundle.
    for name in ('ks_scale_column','ks_scale_evaluate'):
        if name not in local:
            continue
        current = local[name].replace('cl_params_ks_', '').replace('CL_PARAMS_KS_', '')
        if normalized(current) != normalized(api[name]):
            raise ValueError(f'conflicting kernel scale operation {name}')
        names.remove(name)
    return module+' import '+', '.join(names)+'\n'+body


if __name__ == '__main__':
    sys.path.insert(0,str(here.parents[1]/'oracle'))
    from groups import assemble
    from join import import_records, src
    work = Path(sys.argv[1]).resolve()
    work.mkdir(parents=True,exist_ok=True)
    source, paths = assemble()
    own = [path for path in paths if path.startswith('collections/')]
    assert own == ['collections/'+file for file in (here.parent/'sources.txt').read_text().splitlines()]
    (work/'combined.lsrk').write_text(import_records(parent(source, work)))
    shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
    print(len(paths),'parent sources including',len(own),'from collections')
