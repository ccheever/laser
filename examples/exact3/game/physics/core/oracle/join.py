"""Select the transitive game math functions. Keep vendor bodies intact."""
from pathlib import Path
import re,subprocess,sys
# These dependencies close calls from unused game/data text and
# game/collide placement routines when concatenating the full manifest.
# The smaller runtime join keeps the fixed codecs and layer predicate.
manifest_only={
    'vendor/base/fields.lsrk',
    'vendor/base/text.lsrk','vendor/base/number.lsrk',
    'vendor/game/collide/placed.lsrk','vendor/game/collide/pair.lsrk',
    'vendor/game/collide/near.lsrk',
}
WASM_TARGET='wasm32-unknown-unknown'

def native_target():
    # Query the C compiler used for native code, independent of the Python host.
    return subprocess.check_output(['clang','-dumpmachine'],text=True).strip()

def ieee_ties(target):
    arch=target.split('-')[0]
    if arch in ('arm64','aarch64'):return True
    if arch in ('wasm32','x86_64'):return False
    raise ValueError('no measured signed-zero rule for '+target)

def select_target(body,target):
    return select_ties(body,ieee_ties(target))

def join(ieee=None,*,target=None):
    files=Path('modules').read_text().split()
    math=[]
    local=[]
    for p in files:
        if p in manifest_only:continue
        code=Path(p).read_text()
        if p.startswith(("vendor/game/math/","vendor/game/data/","vendor/game/collide/")) and not p.endswith("types.lsrk"):
            math.extend(re.split(r"(?m)(?=^(?:pub )?fn (?:g[md]|co)_)",code.replace("@export_abi\n","")))
        else:local.append(code)
    used=set(re.findall(r"(?:g[md]|co)_\w+",'\n'.join(local)))
    for _ in range(len(math)):
        old=len(used)
        for chunk in math:
            m=re.match(r'(?:pub )?fn ((?:g[md]|co)_\w+)',chunk)
            if m and m[1] in used:used.update(re.findall(r"(?:g[md]|co)_\w+",chunk))
        if old==len(used):break
    selected=[c for c in math if not (m:=re.match(r'(?:pub )?fn ((?:g[md]|co)_\w+)',c)) or m[1] in used]
    gd=Path('vendor/game/data/types.lsrk').read_text()
    local.remove(gd)
    # The optional ordering cursor is used only by the game/data index.
    # It does not participate in fixed row reads or writes.
    gd=re.sub(r"(?m)^\nrecord GDOrder:\n(?:\t.*\n)+","",gd)
    body='\n'.join([local[0],gd,'const GD_NONE: u32=4294967295']+selected+local[1:])
    declarations=re.findall(r"(?m)^(?:pub )?(?:fn|record|const|sum|owner) (\w+)",body)
    assert len(set(declarations))==len(declarations), "duplicate joined declaration"
    if ieee is not None:
        assert target is None
        return select_ties(body,ieee)
    return select_target(body,target or native_target())

def select_ties(body,ieee):
    assert body.count('const PC_IEEE_ZERO: bool=false')==1
    if ieee:
        body=body.replace('const PC_IEEE_ZERO: bool=false','const PC_IEEE_ZERO: bool=true')
    return body
if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser()
    parser.add_argument('--target',default=None,help='destination triple, defaults to the native clang target')
    print(join(target=parser.parse_args().target))

def reachable(code, rows):
    """Limit a mutation replay to functions called by its selected tests."""
    chunks=re.split(r"(?m)(?=^(?:pub )?fn )",code.replace("@export_abi\n",""))
    used=set(re.findall(r"\b\w+(?=\()", "\n".join(rows)))
    functions={}
    for c in chunks[1:]:
        name=re.match(r"(?:pub )?fn (\w+)",c)[1]
        assert name not in functions,name
        functions[name]=set(re.findall(r"\b\w+(?=\()",c))
    while True:
        deps=set().union(*(functions.get(k,set()) for k in used))
        if deps<=used:break
        used.update(deps)
    # Keep all top-level types and constants in their original positions.
    result=[chunks[0]]
    for name,c in zip(functions,chunks[1:]):
        if name in used:result.append(c)
        else:
            extra=re.search(r"(?m)^(?:const|record|sum) ",c)
            if extra:result.append(c[extra.start():])
    return "\n".join(result)
