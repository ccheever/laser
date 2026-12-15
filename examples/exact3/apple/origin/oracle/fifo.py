from pathlib import Path
import shutil

def source():
    arrivals=[line.split()[1:] for line in Path('oracle/vectors.txt').read_text().splitlines() if line.startswith('route ')]
    assert arrivals
    tests=['pub fn test_ao_arrival_order() -> bool:', '\tfacets fuel',
           '\tvar rows: Arena[AoArrival]=arena_new(0)', '\tvar data: Arena[u8]=arena_new(0)',
           '\tvar head: u32=0','\tvar m: FixedArray[u64,8]=fixed_new()', '\tvar dst: FixedArray[u8,1]=fixed_new()']
    for tag,waiting,queued in arrivals:
        tests.extend([f'\tif (rows.len!=0)!={waiting}: return false', f'\tm[0]={tag}',
                      f'\tif ao_push(edit rows:, edit data:, meta: m.as_slice(), payload: b"")!={queued}: return false'])
    for tag,_,_ in arrivals:
        tests.append(f'\tif not ao_pop(edit rows:, edit data:, edit head:, edit meta: m.as_mut_slice(), edit dst: dst.as_mut_slice()) or m[0]!={tag}: return false')
    tests.append('\treturn rows.len==0')
    return '\n'.join(Path(f+'.lsrk').read_text() for f in ('types','queue','oracle/queue'))+'\n'+'\n'.join(tests)+'\n'

def owner(work,run):
    shutil.copyfile('oracle/vectors.txt',work/'vectors.txt')
    shutil.copyfile('oracle/owner.rs',work/'owner.rs')
    run(['rustc','--edition=2021','owner.rs','-Lnative=.','-lstatic=queue','-o','owner'],rung=2)
    return int(run([work/'owner'],rung=2))
