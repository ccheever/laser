from pathlib import Path
import os,re,shutil

root=Path(__file__).resolve().parent.parent

modules=['shared/'+name+'.lsrk' for name in ('occurrences','locals','scope_walk','facts')]
modules+=['vendor/contract/types/shared/'+name+'.lsrk' for name in ('checked','lexical','checked_shapes','inferred','ternaries','component_lookup')]

modules+=['shared/syntax_index.lsrk','vendor/contract/syntax/shared/document.lsrk']

def join(work):
    parts=['vendor/base/'+s+'.lsrk' for s in ['fields','text','radix','number']]
    parts+=(root/'sources.txt').read_text().splitlines()
    # The parent publishes records and schema/common via base.txt. Standalone
    # visitors use the byte-checked snapshot in this group.
    parts.insert(parts.index("vendor/num/decimal.lsrk"),"vendor/num/records.lsrk")
    parts.insert(parts.index("vendor/kernel/style/vendor/kernel/schema/rom.lsrk")+1,
                 "vendor/kernel/style/vendor/kernel/schema/common.lsrk")
    lines=[]
    imports=[]
    for rel in parts:
        source=(root/rel).read_text().expandtabs(2)
        imports.extend(x for x in source.splitlines() if x.startswith('from "') and x.split('"')[1] in {Path(m).name for m in modules})
        lines.extend(x for x in source.splitlines() if not x.startswith('from '))
    code='\n'.join(imports+lines)+'\n'
    shared=root.parent/'types.lsrk'
    if not shared.exists() and 'WC_SHARED_TYPES' in os.environ:
        shared=Path(os.environ['WC_SHARED_TYPES'])
    if shared.exists():
        shutil.copyfile(shared,work/'types.lsrk')
        for module in modules:
            shutil.copyfile(shared.parent/module,work/Path(module).name)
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
        text+=count_admission(literal)+count_occurrences(literal)
        import count_services
        text+=count_services.walk()+count_services.document(literal)
        text+="\n"+(root/"repro/count-scope.lsrk").read_text()
        for i,line in enumerate((root/'oracle/scopes.tsv').read_text().splitlines()):
            src,want=line.split('\t')
            text+=f'\npub fn test_cl_wc_scope_{i}() -> bool:\n  facets no_gc, fuel\n'
            text+=f'  return cl_wc_plan_is(t:{literal(src)},want:{literal(want)})\n'
    ops={int(r.split('\t')[0]) for r in rows}
    if 3 in ops:
        text+=(root/'oracle/part_bounds.lsrk').read_text()
    if 2 in ops:
        text+=(root/'oracle/span_bounds.lsrk').read_text()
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

def count_occurrences(literal):
    # Equal coordinates, two sibling arrow scopes. Only the second
    # identifier is numeric. Reverse or lose the replies and its site moves.
    import struct
    def tree(first,second):
        def row(end,parent,index,tag,payload=b''):
            return struct.pack('<5IB',end,parent,0,len(payload),index,tag)+payload
        data=row(307,0,0,0)
        for i,reply in enumerate((first,second)):
            p=len(data)
            j=1+5*i
            data+=row(p+143,0,j,65)
            data+=row(p+143,p,j+1,53,bytes(16))
            data+=row(p+117,p+21,j+2,54,bytes(16)+bytes([reply]))
            data+=row(p+117,p+58,j+3,70)
            data+=row(p+143,p+21,j+4,22,b' cats')
        assert len(data)==307
        return literal(data.hex())
    return f"""
pub fn test_cl_wc_occurrences() -> bool:
  facets no_gc, fuel
  let t={tree(2,1)}
  var visits:Arena[ClOccurrence]=arena_new(0)
  var memo=cl_occ_begin(generation:4294967301)
  if not cl_wc_validate(t:,counts:true): return false
  if cl_wc_count_index(t:,edit visits:,edit memo:)!=0: return false
  if visits.len!=11 or memo.head!=8 or visits.at(8).previous!=3: return false
  if visits.at(3).scope!=2 or visits.at(8).scope!=7: return false
  if visits.at(3).inference!=1 or visits.at(8).inference!=2: return false
  if cl_wc_candidate(t:,p:42,visits:,generation:memo.generation)!=0: return false
  if cl_wc_candidate(t:,p:185,visits:,generation:memo.generation)!=222: return false
  if cl_wc_candidate(t:,p:185,visits:,generation:5)!=CL_WC_BAD: return false
  if cl_occ_infer(edit rows:visits,edit memo:,scope:2,id:8,type_id:0): return false
  if cl_occ_infer(edit rows:visits,edit memo:,scope:7,id:8,type_id:1): return false
  if not cl_occ_clear(edit rows:visits,edit memo:): return false
  if cl_wc_candidate(t:,p:185,visits:,generation:memo.generation)!=CL_WC_BAD: return false
  if not cl_wc_drained(t:,limit:512,want:222): return false
  if not cl_wc_drained(t:{tree(1,1)},limit:512,want:79): return false
  if not cl_wc_drained(t:,limit:0,want:CL_WC_FULL): return false
  return cl_wc_drained(t:{tree(1,0)},limit:512,want:CL_WC_BAD)

fn cl_wc_drained(t:Slice[u8],limit,want:u32) -> bool:
  facets no_gc, fuel
  var visits:Arena[ClOccurrence]=arena_new(0)
  var memo=cl_occ_begin(generation:5)
  var dst:FixedArray[u8,512]=fixed_new()
  let n=cl_wc_count_run(t:,edit visits:,edit memo:,edit dst:dst.as_mut_slice().take_mut(limit))
  if memo.head!=CL_WC_BAD or visits.len!=11: return false
  for i in 0..<visits.len:
    let row=visits.at(i)
    if row.inference!=0 or row.inferred_type!=CL_WC_BAD or row.previous!=CL_WC_BAD: return false
  if want>=CL_WC_FULL: return n==want
  return n>12 and n<=limit and dst.as_slice().read_u32_le(0)==n and dst.as_slice().read_u32_le(4)==want
"""
