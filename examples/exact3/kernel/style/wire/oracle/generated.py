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
    # The complete Rust overlay consumes grid/registry/comparison
    # requests. Replay the same generated grammar through both crates.
    output=ex.parents[3]/'wire-answers.bin'
    answers=[]
    for folder in ('stock','integrated'):
        example=ex.parents[3]/folder/'kernel/style/examples/wire_components.rs'
        shutil.copy(here/'typed.rs',example)
        try:
            opts=dict(env) if folder=='integrated' else {'WIRE_RECORD':'1'}
            opts['WIRE_ANSWERS']=str(output)
            answers.append(cargo(folder,'run','-p','exact-kernel-style','--example','wire_components',env=opts))
        finally:
            example.unlink(missing_ok=True)
    assert answers[0]==answers[1],answers
    n,raw=answers[0].split(' ',1)
    counts=json.loads(raw)
    assert int(n)>=1000000 and len(counts)==5 and all(0<x<int(n) for x in counts)
    stage['components']=dict(per_entry=int(n),seed='387712',accepted=dict(zip(
        ['tracks','placement','color','optional_color','comparison'],counts)))
    print('wire components',n,counts,flush=True)
    output.unlink()
