import json,struct
from pathlib import Path

def lit(v):
    if isinstance(v,str): v=v.encode()
    if isinstance(v,list): v=struct.pack('<%dI'%len(v),*v)
    if isinstance(v,bytes):
        return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else '\\x%02x'%b for b in v)+'"'
    return str(v).lower()

def expr(name,**args):
    return name+'('+','.join(k+': '+lit(v) for k,v in args.items())+')'

def case(row):
    if row[0]=='tree':
        _,text,nodes,tags,replies,h,s,result,calls,p=row
        return expr('cl_graphics_tree_case',text=text,rows=nodes,tags=tags,answers=replies,calls=calls,expected=result,hoist=h,success=s,plain=p)
    if row[0]=='ink':
        _,tag,t,e,a,f,g,d=row
        return expr('cl_graphics_ink_case',tag=tag,text=t,exprs=e,attrs=a,face=f,guard=g,expected=d)
    if row[0]=='tint':
        _,t,e,a,n,s,m,d,msg=row
        return expr('cl_graphics_tint_case',text=t,exprs=e,attrs=a,tree=n,classes=s,lowered=m,expected=d,message=msg)
    raise ValueError(row)

def generate(prefix,cases,size):
    tests=''
    for start in range(0,len(cases),size):
        tests+=f'\n@export_abi\npub fn test_cl_graphics_{prefix}_{start}() -> bool:\n  facets no_gc, fuel\n'
        for c in cases[start:start+size]: tests+='  if not ('+c+'): return false\n'
        tests+='  return true\n'
    return tests

def suite(rows,cases):
    result=generate('tags',cases,24)+Path('oracle/trees.lsrk').read_text()
    result+=Path('oracle/colors.lsrk').read_text()
    unique=list(map(json.loads,dict.fromkeys(rows)))
    for key,size in [('tree',3),('ink',10),('tint',6)]:
        result+=generate(key,[case(r) for r in unique if r[0]==key],size)
    return result+symbol_tests(unique)

def symbol_tests(unique):
    checks=[]
    for r in unique:
        if r[0]=='apple':
            _,sf,index=r
            checks.append(f'cl_symbols_apple({lit(sf)})=={index if index is not None else "CL_NONE"}')
        if r[0]!='symbols':continue
        _,text,e,data,cat,prior,changes,used,computed,lint,refusal,literals,constant=r
        def check(op,expected,message,flag=prior):
            return expr('cl_graphics_symbol_case',text=text,exprs=e,data=data,catalog=cat,op=op,prior=flag,expected=expected,message=message)
        def effect(op,events):
            answers=[]
            msg=b''
            for offset,kind,detail,value in events:
                start=len(msg)
                msg+=value.encode()
                answers.extend([offset,kind,detail,start,len(msg)])
            checks.append(check(op,answers,msg))
        none=4294967295
        changes=[(i,1,used[0] if used and v.startswith('symbol:icon|') else none,v) for i,v in changes]
        if computed: changes.append((0,2,none,''))
        effect(0,changes)
        effect(1,[(i,k,none,v) for i,k,v in lint])
        effect(2,[(none-1,5,none,refusal)] if refusal else [])
        ids=[i for i in range(0,len(e),6) if e[i]==1] if e[0]!=2 else []
        assert [text.encode()[e[i+2]:e[i+2]+e[i+3]].decode() for i in ids]==literals
        checks.append(check(3,ids,''))
        if e[0]==2: checks.append(check(4,[],constant or '',constant is None))
    return Path('oracle/symbols.lsrk').read_text()+generate('symbols',checks,8)
