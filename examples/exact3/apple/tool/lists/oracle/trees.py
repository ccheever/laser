import re
from cases import array

def encode(x):
    if not isinstance(x,dict): return [0,0],[]
    info,values=[],[]
    for key,nodes in sorted(x.items()):
        if not isinstance(nodes,list):
            info.extend([int(key),0xffffffff])
            continue
        info.extend([int(key),len(nodes)])
        for node in nodes:
            if not isinstance(node,dict):
                values.extend([0]*4)
                continue
            assert set(node)<=set('abc') and all(v>0 for v in node.values())
            values.extend([1]+[node.get(k,0) for k in 'abc'])
    return info,values

def render(args):
    a,b,reply=args
    body,params=[],[]
    limit=0
    for letter,obj in [('a',a),('b',b)]:
        keys,values=encode(obj)
        for name,xs in [(letter,keys),(letter+'v',values)]:
            lines,t=array(name,'u32',xs)
            body.extend(lines)
            params.append(name+': '+t)
        limit=max([limit]+[n for n in keys[1::2] if n<0xffffffff])
    n=2+12*limit
    body.append(f'var report: FixedArray[u32,{n}]=fixed_new()')
    body.append('let code=at_lists_trees('+', '.join(params)+', edit report: report.as_mut_slice())')
    expected=[0]*n
    if isinstance(reply,list):
        expected[:2]=reply
        code=0
    elif reply.startswith('tree: property differences:'):
        code=9
        last=-1
        for line in reply.splitlines()[1:]:
            m=re.fullmatch(r'node\[(\d+)\]\.([abc]): (\d+) diffs \(item (\d+): (.*?) vs (.*)\)',line)
            idx,p,count,item,x,y=m.groups()
            def atom(s):
                if s=='None': return 0
                return int(re.fullmatch(r'Some\(Number\((\d+)\)\)',s)[1])
            pos=2+int(idx)*12+'abc'.index(p)*4
            assert last<pos<n
            last=pos
            expected[pos:pos+4]=[int(count),int(item),atom(x),atom(y)]
    else:
        reasons=['fresh tree map missing','recycled tree map missing','item key sets differ',
                 'fresh item nodes not array','recycled item nodes not array','node count',
                 'fresh node not object','recycled node not object']
        code,=[i+1 for i,s in enumerate(reasons) if s in reply]
        return body+[f'return code=={code}']
    body.append(f'if code!={code}: return false')
    for i,x in enumerate(expected):
        if code==9 and i<2: continue
        body.append(f'if report[{i}]!={x}: return false')
    return body+['return true']
