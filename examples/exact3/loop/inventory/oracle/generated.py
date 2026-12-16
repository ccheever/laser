from pathlib import Path as P
import shutil,re

def compare(run,base,work,stage):
    examples=base/'loop/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('oracle/generated.rs',examples/'inventory_cases.rs')
    shutil.copy('oracle/adapter/lock.rs',examples/'adapted.rs')
    shutil.copy(stage/'abi/inventory.rs',examples)
    cmd=['cargo','rustc','--locked','--offline','-p','exact-loop','--example','inventory_cases','--',
         '-C','opt-level=3','-L',str(stage),'-lstatic=inventory']
    run(cmd,base,CARGO_TARGET_DIR=str(work/'stock'))
    log=run([work/'stock/debug/examples/inventory_cases'],base)
    count,accepted=re.search('compared=(\\d+) accepted=(\\d+)',log).groups()
    assert int(count)>=1_000_000 and 0<int(accepted)<int(count)
    return dict(command=' '.join(cmd[:-2]+['$K_BUILD',cmd[-1]]),compared=int(count),accepted=int(accepted))
