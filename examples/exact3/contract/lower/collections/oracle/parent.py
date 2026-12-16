"""Reconcile the collections API with the lead's flat lowerer before import_records."""
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent


if __name__ == '__main__':
    sys.path.insert(0,str(here.parents[1]/'oracle'))
    from groups import assemble, production_source
    from join import src
    work = Path(sys.argv[1]).resolve()
    work.mkdir(parents=True,exist_ok=True)
    source, paths = assemble()
    own = [path for path in paths if path.startswith('collections/')]
    assert own == ['collections/'+file for file in (here.parent/'sources.txt').read_text().splitlines()]
    source,paths=production_source(work,source,paths)
    (work/'combined.lsrk').write_text(source)
    shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
    print(len(paths),'parent sources including',len(own),'from collections')
