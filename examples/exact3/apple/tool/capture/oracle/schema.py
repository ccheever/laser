"""Static K package data and the reachable module-schema declarations."""
import ast,json,os,re,shutil,subprocess
from pathlib import Path
from workspace import work

# The clipboard package is a fixed declaration, independent of Exact3
# source. Store its typed loan using the published schema field order.
def data():
    source=Path('vendor/package.lsrk').read_text().split('=b',1)[1].splitlines()[0]
    package=json.loads(ast.literal_eval(source))
    records={'shapes':12,'operations':15,'providers':26,'targets':23,
             'resources':10,'fields':11,'args':11,'slices':25,'schema':27}
    tags={'kind':(100,['first-party']),'target':(101,['ios','macos','tvos','android','web','linux','windows']),
          'affinity':(103,['main','pool']),'contention':(104,['queue']),'receipt_class':(108,['unattended'])}
    def row(tag,content):
        return (len(content)+1).to_bytes(4,'little')+bytes([tag])+content
    def pack(k,v):
        if v is None:return row(0,b'')
        if isinstance(v,bool):return row(3,bytes([v]))
        if isinstance(v,int):return row(2,v.to_bytes(8,'little'))
        if isinstance(v,list):return row(6,b''.join(pack(k,x) for x in v))
        if isinstance(v,dict):
            if k in ('type','result','inner','grants'):
                name=v['kind']
                id={'unit':0,'string':4,'bytes':5,'option':6,'named':9,'capability':0}[name]
                payload=pack('',id)+b''.join(pack(key,val) for key,val in v.items() if key!='kind')
                return row(52 if k=='grants' else 50,payload)
            return row(records[k],b''.join(pack(key,val) for key,val in v.items()))
        if k=='default_for_targets':k='target'
        if k in tags:
            tag,values=tags[k]
            return row(tag,values.index(v).to_bytes(8,'little'))
        return row(1,v.encode())
    return pack('schema',package)

def constant():
    raw=''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data())
    return 'const AT_CAPTURE_PACKAGE: Slice[u8]=b"'+raw+'"\n'

def project(paths):
    blocks={}
    for path in paths:
        for m in re.finditer(r'^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+[ \t][^\n]*)*',path.read_text(),re.M):
            blocks[m[1]]=(path,m[0])
    need=set()
    def walk(body):
        for name in re.findall(r'\b\w+\b',re.sub(r'//[^\n]*|b"(?:\\.|[^"\\])*"','',body)):
            if name in blocks and name not in need:
                need.add(name)
                walk(blocks[name][1])
    root=Path('provider/swift.lsrk').read_text()
    walk(root)
    return [p for p in paths if any(blocks[k][0]==p for k in need)],'\n\n'.join(b for k,(_,b) in blocks.items() if k in need)+'\n'+constant()+root

def source():
    assert Path('provider/package.lsrk').read_text()==constant()
    joined=project([Path('vendor/schema')/p for p in Path('provider/order').read_text().splitlines()])[1]
    # The provider links beside capture. Keep its shared base symbols private.
    deps,entry=joined.split('@export_abi')
    return re.sub(r'^pub fn ', 'fn ',deps,flags=re.M)+'@export_abi'+entry

if __name__=='__main__':
    origin=Path('../../../modules/schema')
    paths,_=project([origin/p for p in (origin/'oracle/order').read_text().splitlines()])
    names=[]
    for path in paths:
        name=path.relative_to(origin)
        dest=Path('vendor/schema')/name
        dest.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(path,dest)
        names.append(str(name))
    Path('provider/order').write_text('\n'.join(names)+'\n')
    Path('provider/package.lsrk').write_text(constant())
    print(len(source()),names)
