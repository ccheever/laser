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
    return result+generate('tree',[case(json.loads(row)) for row in dict.fromkeys(rows)],3)
