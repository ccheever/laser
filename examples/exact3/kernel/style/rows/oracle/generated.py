import shutil,json
from pathlib import Path
here=Path(__file__).parent
def generated(cargo,ex,stage,env):
    f=ex/'rows_generated.rs'
    shutil.copy(here/'grammar.rs',f)
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',f.stem,env=env)
    finally:
        f.unlink(missing_ok=True)
    n,invalid,masks,raw=out.split(' ',3)
    counts=json.loads(raw)
    names='values elliptical text_box_edge line_height absolute_length auto_i32 text_unsets projections comma pair color shape_margin length'.split()
    assert len(names)==len(counts) and int(n)>=1000000 and all(0<x<int(n) for x in counts),counts
    assert int(invalid)>0 and int(masks)>4000
    stage['rows_generated']=dict(per_entry=int(n),seed='8749237',positive=dict(zip(names,counts)),invalid_str=int(invalid),mask_replays=int(masks))
    print('rows',out.strip(),flush=True)
