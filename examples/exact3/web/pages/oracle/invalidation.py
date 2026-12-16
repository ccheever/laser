"""Exercise cache and vendor drift without launching a mutation worker."""
import json
from pathlib import Path
from unittest.mock import patch

import mutations
from stage import vendor_check


def changed(path):
    read=Path.read_bytes
    def altered(self):
        data=read(self)
        return data+b'\n' if self==path else data
    return patch.object(Path,'read_bytes',altered)


def check():
    vendor_check()
    cache=json.loads(Path('oracle/retained.json').read_text())
    files={p.name for p in Path('.').glob('*.lsrk')}
    assert files==set(cache)
    def invalid():
        return {name for name in files if mutations.fingerprints(Path(name))!=cache[name]['inputs']}
    assert not invalid()
    for source,expected in [
            ('head.lsrk',{'head.lsrk'}),
            ('oracle/guards/rows.lsrk',{'rows.lsrk'}),
            ('oracle/audit.lsrk',files),
            ('oracle/observed.tsv',files),
            ('oracle/mutant.py',files),
            ('../types.lsrk',files),
            ('../shared/file_map.lsrk',files),
            ('vendor/plan/debug.lsrk',files),
            ('vendor/base/007/json.lsrk',files)]:
        with changed(Path(source)):
            assert invalid()==expected,source
        print(source,len(expected),'invalidated')
    groups=['location/'+s for s in ('interface','model','restore','table','url')]
    for module in [*groups,'plan/debug','route/geometry','route/vendor/location/url']:
        path=Path('vendor')/(module+'.lsrk')
        with changed(path):
            try:
                vendor_check()
            except ValueError as e:
                assert str(path) in str(e),e
            else:
                raise AssertionError(path)
        print(path,'drift rejected')


if __name__=='__main__':
    check()
