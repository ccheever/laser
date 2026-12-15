from pathlib import Path
import os,re,shutil

root=Path(__file__).resolve().parent.parent

def join(work):
    parts=['vendor/base/'+s+'.lsrk' for s in ['fields','text','radix','number']]
    parts+=(root/'sources.txt').read_text().splitlines()
    lines=[]
    for rel in parts:
        source=(root/rel).read_text().expandtabs(2)
        lines.extend(x for x in source.splitlines() if not x.startswith('from '))
    code='\n'.join(lines)+'\n'
    shared=root.parent/'types.lsrk'
    if not shared.exists() and 'WC_SHARED_TYPES' in os.environ:
        shared=Path(os.environ['WC_SHARED_TYPES'])
    if shared.exists():
        shutil.copyfile(shared,work/'types.lsrk')
        names=re.findall(r'^pub record (Cl\w+):',shared.read_text(),re.M)
        used=set(re.findall(r'\bCl\w+',code))
        code=''.join(f'from "types.lsrk" import {x}\n' for x in names if x in used)+code
    return code

def tests(rows,literal):
    text=(root/'oracle/replay.lsrk').read_text()
    for i in range(0,len(rows),12):
        text+=f'\npub fn test_cl_wc_cases_{i}() -> bool:\n  facets no_gc, fuel\n'
        for row in rows[i:i+12]:
            op,src,out=row.split('\t')
            text+=f'  if not cl_wc_replay(op:{op},t:{literal(src)},want:{literal(out)}): return false\n'
        text+='  return true\n'
    if any(row.startswith('21\t') for row in rows):
        text+=count_admission(literal)
        text+="\n"+(root/"repro/count-scope.lsrk").read_text()
        for i,line in enumerate((root/'oracle/scopes.tsv').read_text().splitlines()):
            src,want=line.split('\t')
            text+=f'\npub fn test_cl_wc_scope_{i}() -> bool:\n  facets no_gc, fuel\n'
            text+=f'  return cl_wc_plan_is(t:{literal(src)},want:{literal(want)})\n'
    ops={int(r.split('\t')[0]) for r in rows}
    if 22 in ops:
        text+=(root/'oracle/style_bounds.lsrk').read_text()
    if 12 in ops:
        text+=(root/'oracle/contrast_bounds.lsrk').read_text()
        for line in (root/'oracle/channels.tsv').read_text().splitlines():
            i,bits=map(int,line.split())
            if i%16==0:
                text+=f'\npub fn test_cl_wc_channel_{i}() -> bool:\n  facets no_gc, fuel\n'
            text+=f'  if f32_to_bits(cl_wc_channel({i}))!={bits}: return false\n'
            if i%16==15:text+='  return true\n'
    return text

def count_admission(literal):
    # No valid Rust AST can have a partial binary field. Reject it in
    # both K entries before a zero-capacity output can mask the error.
    import struct
    text='\npub fn test_cl_wc_count_admission() -> bool:\n  facets no_gc, fuel\n'
    text+='  var commands:FixedArray[u32,2]=fixed_new()\n  var dest:FixedArray[u8,1]=fixed_new()\n'
    for tag,width in [(53,16),(54,17),(56,8)]:
        for size in [width-1,width,width+1]:
            end=42+size
            t=struct.pack('<5IB',end,0,0,0,0,0)+struct.pack('<5IB',end,0,0,size,1,tag)+bytes(size)
            valid=size==width
            samples=[(t,valid)]
            if valid:
                for i in [0,21,25,33,37]:
                    samples.append((t[:i]+b'\xff'*4+t[i+4:],False))
                if tag==54:samples.append((t[:-1]+b'\x03',False))
            for raw,ok in samples:
                a,b=('2','0') if ok else ('CL_WC_BAD','CL_WC_BAD')
                cap='2' if ok else '0'
                arg=literal(raw.hex())
                text+=f'  if cl_warnings_count_plan(t:{arg},edit dst:commands.as_mut_slice().take_mut({cap}))!={a}: return false\n'
                text+=f'  if cl_warnings_counts(t:{arg},edit dst:dest.as_mut_slice().take_mut(0))!={b}: return false\n'
    return text+'  return true\n'
