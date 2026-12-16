import sys,os,tempfile
from pathlib import Path
import check as c
from faults import faults
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
    c.work=Path(temp)
    source=c.stage()
    print(c.exercise(source),flush=True)
    for name,(before,after) in faults.items():
        if len(sys.argv)>1 and name not in sys.argv[1:]: continue
        assert before in source,name
        try:
            c.exercise(source.replace(before,after,1),True)
            print(name,'refused',flush=True)
        except Exception as exc:
            print(name,'ERROR',exc,flush=True)
