from pathlib import Path
import struct
here=Path(__file__).resolve().parent

def lit(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def suite(plans,only=None):
    tests=(here/'compare.lsrk').read_text()
    for i,row in enumerate((here/'limits.txt').read_text().splitlines()):
        tag,n,want=row.split()
        tests+=f'\npub fn test_cl_term_limit_{i}() -> bool:\n  return cl_termination_site_bound_holds_for_all_admitted_values(tag: {tag}, steps: {n})=={want}\n'
    for line in plans.splitlines():
        name,mode,*fields=line.split(' ')
        if only and name not in only:continue
        # Application and corpus contracts are replayed natively and on wasm32. Their
        # literal tables are too large for a Pilot test function.
        if name.startswith(('app_','src_')):continue
        # A compiled contract's checked spans and compiler warnings follow;
        # the native and wasm replays compare those.
        p,text,code,d,spans,w=map(bytes.fromhex,fields[:6])
        count=struct.unpack_from('<I',w)[0]
        off=4
        for i in range(count):off+=24+sum(struct.unpack_from('<II',w,off+16))
        # Fixed buffers for the replay only. The production caller retries.
        size=3072
        if name.startswith(('branch','snapshot_')): size=6144
        if name.startswith(('depth','callback_','past_','scope','work','names')): size=24576
        size={'scope192':65536,'names1024':131072,'work384':49152,
              'work5632':458752,'work2048':180224,'work512':65536}.get(name,size)
        tests+=f'''
pub fn test_cl_term_{name}() -> bool:
  var p: FixedArray[u32,{len(p)//4}]=fixed_new()
  var spans: FixedArray[u32,{max(1,len(spans)//4)}]=fixed_new()
  var m: FixedArray[u64,{size}]=fixed_new()
  var b: FixedArray[u8,{max(64,len(w)+128)}]=fixed_new()
  let _=cl_term_test_words(edit dst: p.as_mut_slice(), data: {lit(p)})
  let _=cl_term_test_words(edit dst: spans.as_mut_slice(), data: {lit(spans)})
  let mapdata=spans.as_slice()
  return cl_term_test_plan(edit m: m.as_mut_slice(), edit b: b.as_mut_slice(), p: p.as_slice(), text: {lit(text)}, code: {lit(code)}, mode: {mode}, d: {lit(d)}, spans: mapdata.take({len(spans)//4}), w: {lit(w[off:])})
'''
    return tests+(here/'private.lsrk').read_text()
