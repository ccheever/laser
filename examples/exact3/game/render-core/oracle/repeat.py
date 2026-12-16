"""Repeat the integrated measurements on the exact binaries from ./check.sh bench."""
import runpy
import sys
from pathlib import Path

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    trial=work/'repeat'
    trial.mkdir(exist_ok=True)
    runner=runpy.run_path('oracle/schedule/check.py')['compare_frames']
    import contextlib
    for name,rust,joined in [
        ('frame','ship','integrated'),('timed','ship_timed','integrated_timed'),
        ('deadline','ship_deadline','joined_deadline'),('payload','ship_payload','joined_payload'),
        ('device','ship_device','joined_device'),('zero','ship_zero','joined_zero'),('buffers','ship_buffers','joined_buffers'),
        ('msaa','ship_msaa','joined_msaa'),('named','ship_named','joined_named'),('lazy','ship_lazy','joined_lazy'),('allocation','ship_allocation','joined_allocation'),
        ('hints','ship_hints','joined_hints')
    ]:
        log=trial/(name+'.log')
        with log.open('w') as stream, contextlib.redirect_stdout(stream):
            runner(rust,joined)
        rows=log.read_text().splitlines()
        assert len(rows)==24
        (trial/(name+'.csv')).write_text('\n'.join(rows[:22])+'\n')
        print(name,rows[22],flush=True)
