import os,re
from pathlib import Path as P

def take(file,*names):
    src=P(file).read_text()
    out=[]
    for name in names:
        pos=re.search(r'^(?:pub )?(?:fn|record) '+name+r'[:(]',src,re.M).start()
        end=src.find('\n\n',pos)
        out.append(src[pos:end if end!=-1 else None].expandtabs(2))
    return '\n\n'.join(out)+'\n'

def join(files):
    return ''.join(re.sub('^from .*\\n','',P(file).read_text(),flags=re.M)+'\n' for file in files)

def shared(*stores):
    root=P(os.environ.get('CE_ROUTES_ENGINE','..'))
    records=['CeSpan', 'CeEntries', 'CeRouteFence', 'CeRoutesVisit']
    if 'commands' in stores: records.append('CeHostCommand')
    code=take(root/'types.lsrk',*records).replace('  ','\t')
    for store in stores:
        body=join([root/'shared'/(store+'.lsrk')])
        if store=='shown':
            body=body[body.index('pub record CeCoverStore:'):]
        code+=re.sub(r'^pub fn (?=.*Arena\[)', 'fn ',body,flags=re.M)
    return code

def deps():
    return take('vendor/base/007/number.lsrk','base_integer')+take('vendor/route/geometry.lsrk','route_hinge')+take('vendor/state/state.lsrk','ce_state_points','ce_state_round','CeStateGeometry','ce_split_geometry_at','ce_state_geometry')+take('vendor/windows/window.lsrk','ce_broadcast_auth_fence_if_attached')

def verify():
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in sorted(P('vendor').rglob('*')):
        if not file.is_file(): continue
        owner=file.parts[1]
        if owner=='core-route':
            original=P('../../core-route')/file.relative_to('vendor/core-route')
            assert original.read_bytes()==file.read_bytes(),file
            if 'base' in file.parts:
                assert file.read_bytes()==(latest/file.name).read_bytes(),file
                print(file,'matches',latest/file.name)
            print(file,'matches',original)
            continue
        folder={'location':P('../../../location'),'engine':P('../engine'),'base':latest,'route':P('../../../route'),'state':P('../state'),'windows':P('../windows')}[owner]
        original=folder/(file.relative_to('vendor/route') if owner=='route' else file.name)
        if original.exists() or owner in ('base','route'):
            assert file.read_bytes()==original.read_bytes(),file
            print(file,'matches',original)

def route():
    src=P('vendor/base/007/text.lsrk').read_text()
    scalar=src[src.index('pub fn base_scalar('):src.index('// Case data')]
    names='geometry values codec vendor/location/store vendor/location/url location table index chain router project runner api'
    return scalar.replace('@export_abi','').replace('pub fn ','fn ').expandtabs(2)+'\n'.join(P('vendor/route',n+'.lsrk').read_text() for n in names.split())+'\n'+P('packet.lsrk').read_text().expandtabs(2)

def spelling():
    return take('vendor/location/study.lsrk','loc_reason','loc_reason_id','loc_display')+P('spelling.lsrk').read_text().expandtabs(2)

def bundle():
    return route()+'\n'+spelling()

def compile_route(run,laser,work,abi):
    path=work/'route.lsrk'
    path.write_text(bundle())
    run(laser,'build',path,'--lean','--release','--target=native64','--symbol-prefix','ce_route_provider_','--emit-abi',abi,'--static-lib',abi/'libprovider.a')
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',work/'provider.wasm')

def canonical():
    root=P('vendor/core-route')
    order=(root/'order').read_text().split()
    parts=[]
    for stem in order[:order.index('declarations')+1]:
        body=(root/(stem+'.lsrk')).read_text()
        if stem.startswith('vendor/'):
            body=re.sub('^(from .*|@export_abi)$','',body,flags=re.M)
        parts.append(body.expandtabs(2))
    return '\n'.join(parts)

def location(run,laser,work,abi):
    path=work/'location.lsrk'
    path.write_text(canonical())
    run(laser,'build',path,'--lean','--release','--target=native64','--symbol-prefix','ce_route_location_','--emit-abi',abi,'--static-lib',abi/'liblocation.a')
    run(laser,'build',path,'--lean','--release','--target=wasm32','-o',work/'location.wasm')
