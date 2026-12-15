"""Keep private projection boundary checks independent of generated vectors."""
from pathlib import Path


def followup(work, run, laser, source, tests):
    extra = Path('oracle/boundary.lsrk').read_text()
    (work / 'more.lsrk').write_text(source + tests + extra)
    run(2, laser, 'test', 'more.lsrk', extra_private=2)
    for row in Path('oracle/followup.tsv').read_text().splitlines():
        old, new = row.split('\t')
        assert source.count(old) == 1, old
        (work / 'more_fault.lsrk').write_text(source.replace(old, new) + tests + extra)
        run(2, laser, 'test', 'more_fault.lsrk', refuse=True, seed=old, replacement=new)
        print('refused', old, flush=True)
