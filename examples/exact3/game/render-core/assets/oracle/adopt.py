"""Resolve published imports in scratch without editing the lead's manifests."""
from pathlib import Path
import re

assets=Path(__file__).resolve().parents[1]
root=assets.parent
units=['ranges.lsrk','catalog.lsrk']
contracts=['reach']

def body(text):
    return re.sub('^from .*','',text,flags=re.M)

def registered():
    from join import linked_source
    return linked_source(root/'shared/registered.lsrk')

def extra():
    from providers import index_data
    storage=(root/'storage/index.lsrk').read_text().split('// A read never')[0]
    providers=[(root/'shared/contracts'/f'{name}.lsrk').read_text() for name in contracts]
    return body('\n'.join([index_data(),storage,*providers]))

def source():
    from group import source as standalone
    return standalone(assets)+'\n'+registered()+'\n'+extra()+'\n'+body('\n'.join((assets/file).read_text() for file in units))

def stage(scratch):
    # Only the disposable copy of the asset manifest changes. The lead
    # joins the normal storage provider and verifies all imported names.
    assert scratch.resolve()!=root
    group=scratch/'assets'
    manifest=group/'sources.order'
    providers=[]
    for name in contracts:
        file=f'contracts/{name}.lsrk'
        if file not in (scratch/'shared/sources.order').read_text().split():
            providers.append((scratch/'shared'/file).read_text())
    (group/'providers.lsrk').write_text('\n'.join(providers))
    manifest.write_text(manifest.read_text()+'\nproviders.lsrk\n'+'\n'.join(units)+'\n')
