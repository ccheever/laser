"""Assemble the exact diag reader with its certified callees, as in diag/oracle/join.py."""
from pathlib import Path
import re


def assemble(root,work):
    reader=work/'dg_reader.lsrk'
    if not reader.exists(): return
    src=re.sub(r'^from .*?\n','',''+reader.read_text(),flags=re.M)
    defs={}
    for name in ('radix','text','number'):
        content=(root/'vendor/base'/(name+'.lsrk')).read_text()
        content=re.sub(r'^(?:@export_abi|from .*?)\n','',content,flags=re.M)
        starts=list(re.finditer(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',content,re.M))
        for i,match in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(content)
            defs[match[1]]=content[match.start():end].replace('pub record ','record ')
    reader.write_text('from "fields.lsrk" import base_Decimal, base_Width\n'+local(defs,src))
    # The 007 diagnostic renderer also certifies no_alloc. Lean must
    # see the position and UTF-8 callees in the same compilation unit.
    diagnostic=work/'diagnostic.lsrk'
    if diagnostic.exists():
        position=(work/'position.lsrk').read_text()
        defs['base_toml_position']=re.sub(r'^(?:@export_abi|from .*?)\n','',position,flags=re.M)
        src=re.sub(r'^from "position.lsrk" import base_toml_position\n','',diagnostic.read_text())
        diagnostic.write_text(local(defs,src))


def local(defs,src):
    active=set(re.findall(r'\w+',src)) & defs.keys()
    used=set()
    while active:
        name=active.pop()
        used.add(name)
        active|=(set(re.findall(r'\w+',defs[name])) & defs.keys())-used
    return ''.join(v+'\n' for k,v in defs.items() if k in used).replace('pub fn ', 'fn ')+src
