from pathlib import Path

modules=['wake','registry','digest','snapshot','bounds','window','effects','wide']
vendors=['vendor/base/text','vendor/base/checksum']
route=['geometry','values','codec','vendor/location/store','vendor/location/url',
       'location','table','index','chain','router','project','runner','api']

def join(parts):
    return '\n'.join(Path(name+'.lsrk').read_text() for name in parts)

def implementation():
    paths=Path('join.list').read_text().splitlines()
    assert paths==[name+'.lsrk' for name in vendors+modules]
    return join(['../types']+[str(Path(path).with_suffix('')) for path in paths])

def routing():
    # Use the same private UTF-8 subset as the route group's scratch join.
    text=Path('vendor/base/text.lsrk').read_text()
    scalar=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    joined=scalar.replace('@export_abi','').replace('pub fn ','fn ').expandtabs(2)+join(['vendor/route/'+p for p in route])
    return joined

def check_dependencies():
    for path in Path('vendor/base').glob('*.lsrk'):
        versions=sorted(d.name for d in Path('../../../base/snapshot').iterdir()
                        if d.is_dir() and d.name.isdigit())
        matches=[v for v in versions if (src:=Path('../../../base/snapshot',v,path.name)).exists()
                 and path.read_bytes()==src.read_bytes()]
        print(path,'matches base snapshots',matches,flush=True)
        assert versions[-1] in matches,path
    for name in route:
        path=Path('vendor/route',name+'.lsrk')
        assert path.read_bytes()==Path('../../../route',name+'.lsrk').read_bytes(),path
    print("Verified current base and exact-route sources",flush=True)
