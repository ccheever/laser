from pathlib import Path
import re

def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names)
def declarations(file,names):
    # Link only the requested declarations, preserving the vendor bodies.
    code=join(['vendor/'+file])
    lines=re.split(r'(?m)(?=^(?:(?:pub )?(?:fn|record|sum)|const) )',code)
    result=[]
    for name in names.split():
        part,=[s for s in lines if re.match(r'^(?:pub )?(?:fn|record|sum|const) '+name+r'\b',s)]
        result.append(part.rstrip().removesuffix('@export_abi'))
    return '\n'.join(result)
def library():
    return '\n'.join([
        join(['vendor/grants/'+name for name in 'types sha256 text paths process presence'.split()]),
        join(['vendor/base/text','vendor/grants/codec']),
        declarations('grants/sets','gr_cmp'),declarations('grants/subsumes','gr_contains_op'),join(['vendor/grants/json']),
        join(['schema','types','seam','lib','capabilities','uses','activation'])
    ])
