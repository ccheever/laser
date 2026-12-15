import shutil,json
from pathlib import Path
here=Path(__file__).parent
def generated(cargo,ex,stage,env):
    f=ex/'wire_generated.rs'
    shutil.copy(here/'grammar.rs',f)
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',f.stem,env=env)
    finally:
        f.unlink(missing_ok=True)
    n,raw=out.split(' ',1)
    counts=json.loads(raw)
    names='u8 u16 u32 u64 line_height dimension auto_i32 vec2 style_mask string color_value optional_color transitions_structure animations_structure timing_function'.split()
    assert len(names)==len(counts) and int(n)>=1000000 and all(0<x<int(n) for x in counts),counts
    stage['wire_generated']=dict(per_entry=int(n),seed='8749237',accepted=dict(zip(names,counts)))
    print('wire',n,counts,flush=True)
