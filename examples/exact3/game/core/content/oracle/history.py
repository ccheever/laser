"""Use History's exact checkpoint operations for the isolated Content build."""
from pathlib import Path
import os, re, sys, subprocess

group=Path(__file__).resolve().parents[1]
history=group.parent/'history'

def declaration(file, kind, name):
    s=(history/file).read_text()
    m=re.search(r'^(?:@export_abi\n)?(?:pub )?'+kind+' '+name+r'\b.*\n(?:\t.*\n)*',s,re.M)
    assert m, name
    return m[0]

if len(sys.argv)==1:
    print(declaration('checkpoints.lsrk','record','GcHistoryApply')+
          declaration('checkpoints.lsrk','fn','gc_history_apply_next')+
          declaration('control.lsrk','fn','gc_history_restore_input'),end='')
else:
    # Use the owner's actual checkpoint and load routines, including pin
    # accounting, for a second replay of this file's no-registration game.
    sys.path.insert(0,str(history/'oracle'))
    from join import production
    sys.path.append(str(group.parent/'oracle'))
    from shared import joined
    src=production(history.parent,history)
    src+=joined()+(group/'roots.lsrk').read_text()+(group/'oracle/origins.lsrk').read_text()
    src+=declaration('oracle/ownership.lsrk','fn','gc_history_path')
    src+=declaration('oracle/loaded.lsrk','fn','gc_history_loaded_trace')
    cases=[s.split()[1:] for s in Path('vectors').read_text().splitlines() if s.startswith('loaded ')]
    assert cases and cases[0][:2]==['2','1']
    keys='bytes ticks opened restored different confirmed next'.split()
    origins=[s.split()[1:] for s in Path('vectors').read_text().splitlines() if s.startswith('origins ')]
    assert len(origins)==len(cases)==3
    for i,case in enumerate(cases):
        assert len(case)==len(keys)
        args=', '.join(f'{k}: {v}' for k,v in zip(keys,case))
        first,changed,ticks,*measured=origins[i]
        assert [changed,ticks]==case[:2] and len(measured)==6
        names='first changed current child reloaded setups opens loads'.split()
        values=', '.join(f'{k}: {v}' for k,v in zip(names,[first,changed,*measured]))
        src+=f'pub fn test_gc_content_checkpoint_{i}() -> bool:\n\tif not gc_content_loaded_args({values}): return false\n\treturn gc_history_loaded_trace({args})\n'
    Path('open.lsrk').write_text(src)
    run=subprocess.run([os.environ['LASER'],'test','open.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    log=run.stdout
    Path('open.log').write_text(log)
    print(log[-300:])
    assert run.returncode==0 and f'{len(cases)}/{len(cases)} passed' in log
    Path('open.count').write_text(str(len(cases)))
