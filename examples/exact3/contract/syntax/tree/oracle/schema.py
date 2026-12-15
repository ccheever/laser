"""Independently reconstruct the frozen field tables from shared K shapes.
Run directly to detect drift. This check never rewrites the production ROM.
"""
import io
import re
from pathlib import Path
group=Path(__file__).resolve().parents[1]
defs={}
names={}
for kind,name,id,body in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',(group.parent/'shared.lsrk').read_text(),re.M):
    id=int(id)
    if id not in [2,*range(13,110),*range(132,137),*range(138,146),*range(156,166)]:continue
    names[name]=id
    lines=body.strip().splitlines()
    if kind=='record':
        defs[id]=[[(line.split('//')[1] if '//' in line else line.split(':')[1]).strip() for line in lines]]
    else:
        defs[id]=[]
        for line in lines:
            args=line.partition('//')[2].strip().replace(' x 2','; 2')
            parts=[]
            depth=0
            j=0
            for i,c in enumerate(args+','):
                depth+=int(c in '(<[')-int(c in ')>]')
                if c==',' and depth==0 and args:
                    parts.append(args[j:i].strip().split(' ',1)[1])
                    j=i+1
            defs[id].append(parts)
prims={'u32':0,'usize':8,'i32':0,'u16':1,'u8':3,'bool':4,'NonZeroU32':5,'f64':6,'String':7,'&str':7,'str':7,'Arc<str>':7}
# Optional primitives, tuples and entries are standalone rows.
def extra(s,fields):
    if s not in names:
        id=172+sum(x>=172 for x in names.values())
        names[s]=id
        defs[id]=[fields]
    return names[s]
def field(s):
    mode=0
    if s.startswith('Option<'):
        s=s[7:-1]
        mode=1
        if s in prims and prims[s]!=7:return extra(s,[s]),mode
    if s.startswith('Box<'):s=s[4:-1]
    if s.startswith(('HashMap','BTreeMap')):
        s='('+s.split('<',1)[1][:-1]+')'
        mode+=2
    if s.startswith('Vec<'):
        s=s[4:-1]
        mode+=2
        if s=='f64':return extra(s,[s]),mode
    if s.startswith('['):return extra('weights',['u16','u16']),mode
    if s.startswith('('):
        depth=0
        fields=[]
        j=1
        for i,c in enumerate(s):
            depth+=int(c in '(<')-int(c in ')>')
            if c==',' and depth==1:
                fields.append(s[j:i].strip());j=i+1
        fields.append(s[j:-1].strip())
        return extra(s,fields),mode
    s=s.strip('&')
    if s in prims:return prims[s],mode
    id=names[s]
    if len(defs[id])>1 and not any(defs[id]):
        if mode==1:return extra(s+' tag',[s]),mode
        return len(defs[id])+220,mode
    return id,mode
def encode(data):
    return ''.join('\\x%02x'%i for i in data)
types=[];variants=[];fields=[]
for i in range(220):
    if i not in defs:
        types.extend([0,0,0]);continue
    v=len(variants)//3
    types.extend([v%256,v//256,len(defs[i])])
    for args in defs[i]:
        a=len(fields)//2
        variants.extend([a%256,a//256,len(args)])
        for s in args:fields.extend(field(s))

while types[-1]==0:types=types[:-3]
with io.StringIO() as f:
    print('// Frozen shared.lsrk order. Types and variants index (u16 start, u8 count).',file=f)
    print('// Fields index (kind, flags). Bit 0 permits absence, bit 1 denotes a list.',file=f)
    for k,i in names.items():
        if i>=172:print('//',i,k,file=f)
    for name,data in [('TYPES',types),('VARIANTS',variants),('FIELDS',fields)]:
        print(f'const CS_TREE_{name}: Slice[u8]=b"{encode(data)}"',file=f)
    assert f.getvalue()==(group/'schema.lsrk').read_text(), "tree schema differs from shared K declarations"
print(len(defs), "row types,", len(variants)//3, "variants,", len(fields)//2, "fields match")
