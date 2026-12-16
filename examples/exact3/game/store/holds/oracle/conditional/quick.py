"""Run the held scalar boundary cases in a mutation copy."""
import json
import os
from pathlib import Path
import sys
import tempfile

sys.path[0]=str(Path('oracle').resolve())
import run
from records import with_operations


def program():
    paths=[Path(name) for name in ('types.lsrk','shared/loan.lsrk','shared/slot.lsrk',
           'holds/guard.lsrk','holds/conditional.lsrk','holds/oracle/conditional/replay.lsrk')]
    return run.join(with_operations(paths))


def replay(mode):
    code=program()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        path=Path(tmp)/'conditional.lsrk'
        path.write_text(code+'\npub fn gs_fast() -> u32:\n\tif test_gs_conditional(): return 1\n\treturn 0\n')
        assert run.run(run.laser,'run',path,'--entry','gs_fast').strip()=='1'
        if mode=='full':
            path.write_text(code)
            result=json.loads(run.run(run.laser,'test',path,'--json'))
            assert result['ok'] and result['passed']==1
            print(result['arms'])


if __name__=='__main__':
    replay(sys.argv[1])
