import json,struct
from pathlib import Path

def lit(v):
    if isinstance(v,str): v=v.encode()
    if isinstance(v,list): v=struct.pack('<%dI'%len(v),*v)
    if isinstance(v,bytes):
        return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else '\\x%02x'%b for b in v)+'"'
    return str(v).lower()

def expr(function,**args):
    return function+'('+','.join(k+': '+lit(v) for k,v in args.items())+')'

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
    return result+symbol_tests(unique)+svg_tests(unique)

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

def svg_tests(unique):
    import re
    checks=[]
    for r in unique:
        if r[0]=='only':
            checks.append('cl_svg_only_prop('+lit(r[1])+')=='+lit(r[2]))
        if r[0]=='refused':
            tag,msg=r[1:]
            code=0 if not msg else next(i for i,k in enumerate(['','`textPath`','not in','refused','SMIL']) if i and msg.startswith(k))
            checks.append('cl_svg_refused_tag('+lit(tag)+')=='+str(code))
        if r[0]=='content':
            _,tag,inside,parent,msg=r
            checks.append(expr('cl_graphics_svg_case',op=0,tag=tag,name=parent or '',text='',inside=inside,present=parent!=None,handler=False,expected=0,message=msg))
        if r[0]=='length':
            _,name,t,msg=r
            checks.append(expr('cl_graphics_svg_case',op=1,tag='',name=name,text=t,inside=False,present=False,handler=False,expected=0,message=msg))
        if r[0]=='attr':
            _,tag,inside,name,handler,err,msg,called=r
            k={'lower-svg-attr':1,'lower-attr-tag':2,'lower-attr-value':3,'':0}[err]
            if not k and not called:k=4
            if not k and name in 'textX textY textDx textDy x1 y1 x2 y2 fx fy fr markerWidth markerHeight refX refY'.split():
                k=5
                msg={'textX':'x','textY':'y','textDx':'dx','textDy':'dy'}.get(name,name)
            checks.append(expr('cl_graphics_svg_case',op=2,tag=tag,name=name,text='  url(#test)' if name=='clip-path' else '1',inside=inside,present=False,handler=handler,expected=k,message=msg))
        if r[0]=='coerce':
            _,tag,inside,text,words,nums,at,result=r
            assert len(set(nums))<=1
            msg=b''
            expected=[]
            value=0
            for name,op,s,bits in result or []:
                a=len(msg)
                msg+=name.encode()
                b=len(msg)
                msg+=s.encode()
                expected.extend([a,b-a,op,b,len(msg)-b])
                if op==1:value=bits
            repair=re.search(r'is spelled `([^`]+)`',at[1])[1] if at else ''
            checks.append(expr('cl_graphics_coerce_case',tag=tag,inside=inside,text=text,rows=words,number=next(iter(nums),0),index=at[0] if at else 0,repair=repair,changed=int(result!=None),expected=expected,bytes=msg,value=value))
    return Path('oracle/svg.lsrk').read_text()+generate('svg',checks,8)
