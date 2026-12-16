from pathlib import Path
import json,shutil
def generated(cargo,ex,stage,env):
    p=ex/'calc_generated.rs'
    shutil.copy(Path(__file__).with_name('grammar.rs'),p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,counts=data.split(' ',1)
    n=int(count)
    good=json.loads(counts)
    names=['number','container','owner_candidate','node','expression','grid','font','line_height','canonical_grid','owner','without_keyboard','fallback','substitution','keyword','owner_substitutes','entry','wire_font','wire_line','from_css','text_width','text_no_percent']
    assert n>=1000000 and len(good)==len(names) and all(0<x<n for x in good)
    stage['calc_generated']=dict(per_entry=n,seed='497053',expression_seed='0x51379',declarations_seed='0xadc91',entry_seed='0x4841',text_seed='0x7169',accepted=dict(zip(names,good)))
    print('calc',n,good,flush=True)

def numbers(cargo,ex,stage,env):
    p=ex/'expressions.rs'
    shutil.copy(Path(__file__).parents[1]/'extra/expressions.rs',p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    words=data.split()
    count,defined=int(words[0]),int(words[2])
    assert count>=1000000 and 0<defined<count
    stage['float_bits']=dict(nan="class",other="bits",seed=58121077,expressions=count,defined=defined,
                             literals=count,narrowings=count,dimensions=count,dimension_seed="0x4398ac")
    print(data.strip(),flush=True)
