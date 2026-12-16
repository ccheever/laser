import re
from pathlib import Path

def join():
    parts=[]
    for source in sorted(Path("vendor").rglob("*.lsrk"))+sorted(Path(".").glob("*.lsrk")):
        if source.parts[0]=='vendor' and source.parts[1] in ('motion','plan'):continue
        text=source.read_text().expandtabs(2)
        parts.append(re.sub(r'^from "fields.lsrk" import .*$', '', text, flags=re.M))
    return '\n'.join(parts)+'\n'

def audit():
    base=max(Path('../../base/snapshot').glob('[0-9]*'))
    for p in Path('vendor').rglob('*'):
        if not p.is_file() or p==Path('vendor/base/snapshot'):continue
        q=p.relative_to('vendor')
        src=base/q.relative_to('base') if q.parts[0]=='base' else Path('../..')/q
        assert p.read_bytes()==src.read_bytes(),(p,src)
        if 'base' in q.parts:
            published=base.joinpath(*q.parts[q.parts.index('base')+1:])
            assert p.read_bytes()==published.read_bytes(),(p,published)
            print(p,"matches",base.name)
    print('Verified vendor files, base snapshot',base.name)
    return base.name

if __name__=='__main__':print(join())
