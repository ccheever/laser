"""Reproduce the immutable rule table for the pinned app.schema.json.

Run separately to check the data. Building the K library needs only
schema_data.lsrk. Offsets and all table fields are little-endian u32.
"""
from pathlib import Path
import json
import os
import struct

root=json.loads((Path(os.environ['RUST_TREE'])/'tools/browser/app.schema.json').read_text())
patterns={}
rules=[None]
arena=bytearray(4)
cached={}


def add(data):
    if data not in cached:
        cached[data]=len(arena)
        arena.extend(data)
    return cached[data]


def pack(values):
    return struct.pack('<'+'I'*len(values),*values)


def string(s):
    b=s.encode()
    return add(pack([len(b)])+b)


def sequence(rows):
    return add(pack([len(rows)])+b''.join(pack(r) for r in rows)) if rows else 0


def literal(s):
    return json.dumps(s,separators=(',',':'),ensure_ascii=False)


refs={}
def rule(node):
    if type(node)!=dict:
        return 0
    index=len(rules)
    rules.append(None)
    ty=node.get('type')
    mask=0
    for name in ty if isinstance(ty,list) else [ty]:
        mask|={None:0,'array':2,'object':8,'boolean':(1<<8)|(1<<12),'string':64,
               'null':128,'number':(1<<9)|(1<<10)|(1<<11),'integer':1<<15}[name]
    pattern=node.get('pattern')
    if pattern:patterns.setdefault(pattern,len(patterns)+1)
    choices=node.get('enum',[])
    assert all(type(x)==str or x is True for x in choices)
    alternatives=node.get('oneOf',node.get('anyOf',[]))
    prop=node.get('properties',{})
    more=node.get('additionalProperties')
    lo=node.get('minimum')
    hi=node.get('maximum')
    if '$ref' in node:
        refs[index]=node['$ref'].split('/')[-1]
    kind=prop.get('kind',{}).get('enum',[])
    rules[index]=[
        mask,string(literal(ty)),int(node.get('x-manifest-value',False)),
        string(literal(choices)) if choices else 0,
        sequence([(string(x),) if type(x)==str else (0,) for x in choices]),
        string(literal(node['const'])) if 'const' in node else 0,
        rule(node.get('not')),node.get('minLength',0),patterns.get(pattern,0),
        string('Write a string matching '+pattern+'. '+node.get('x-hint','')) if pattern else 0,
        0xffffffff if lo is None else lo+10,
        0 if hi is None else 0xfffffffe if hi==2**64-1 else hi,
        node.get('minItems',0),node.get('maxItems',0),node.get('maxProperties',0),
        int(node.get('uniqueItems',False)),rule(node.get('items')),rule(node.get('propertyNames')),
        sequence([(string(k),) for k in node.get('required',[])]),
        sequence([(string(k),rule(v)) for k,v in sorted(prop.items())]),
        0xffffffff if more is False else rule(more),
        sequence([(rule(v),) for v in alternatives]),int('oneOf' in node),
        sequence([(string(k),) for k in kind]),0]
    return index


assert rule(root)==1
definitions={key:rule(v) for key,v in root['$defs'].items()}
for index,key in refs.items():
    rules[index][-1]=definitions[key]
rules[0]=[0]*25
def byte_literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'


print('// Immutable fields in schema_data.py order. Pattern IDs follow first use.')
for name,idx in patterns.items():
    print('//',idx,name)
print('const CLI_MS_RULES: Slice[u8]='+byte_literal(b''.join(pack(r) for r in rules)))
print('const CLI_MS_TEXT: Slice[u8]='+byte_literal(arena))
