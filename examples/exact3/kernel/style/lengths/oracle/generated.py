import shutil, json
from pathlib import Path
here=Path(__file__).parent
def generated(cargo,ex,stage,env):
    f=ex/'lengths_generated.rs'
    shutil.copy(here/'grammar.rs',f)
    shutil.copy(here/'bridge.inc',ex/'lengths_bridge.inc')
    try:
        out=cargo('stock','run','-p','exact-kernel-style','--example',f.stem,env=env)
    finally:
        f.unlink(missing_ok=True)
    n,raw=out.split(' ',1)
    counts=json.loads(raw)
    names='parse named_length text_style relative_of metric parts family members scale_row scale_item named_in substitute math fold_lengths relative_wire pixels as_written names declared resolved measured'.split()
    assert len(names)==len(counts) and int(n)>=1000000 and all(0<x<int(n) for x in counts), counts
    stage['lengths_generated']=dict(per_entry=int(n),additional_comparisons=['typeface_part','typeface_entry','family_key_of','scale_substitute','wire_cursor','number_in','scale_evaluate'],seed='789153',accepted=dict(zip(names,counts)))
    print('lengths',n,counts,flush=True)


def patches(c,env):
    data=c.work/'patches.bin'
    results=[]
    for key in ('stock','integrated'):
        ex=c.work/key/'kernel/style/examples'
        sample=ex/'lengths_patches.rs'
        shutil.copy(here/'patches.rs',sample)
        try:
            raw=c.cargo(key,'run','-p','exact-kernel-style','--example',sample.stem,
                        '--',key,data,env=env if key=='integrated' else None)
        finally:
            sample.unlink(missing_ok=True)
        results.append(json.loads(raw))
    good,empty,partial=results[0]
    assert results[0]==results[1] and min(results[0])>0 and sum(results[0])>=1000000
    data.unlink()
    c.stage['patches']=dict(seed=390317,accepted=good,rejected=empty,partial=partial)
    print('wire patches',c.stage['patches'],flush=True)
