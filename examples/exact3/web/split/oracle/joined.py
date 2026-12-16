"""Check the lead's release recipe with our actual groups in GROUPS order."""
import json, os, sys
from pathlib import Path

def verify(work):
    root=Path.cwd()
    folder=work/'web-group'
    folder.mkdir(exist_ok=True)
    record={}
    try:
        os.chdir('..')
        sys.path.insert(0,str(Path('oracle').resolve()))
        import join
        groups=['embed','chunks','sanitize','facts','data','routing','pages','events','controls','hooks','surfaces','regions','split']
        join.build(groups,folder,record)
        (work/'joined.json').write_text(json.dumps(record,indent=2)+'\n')
        return record
    finally:
        sys.path.pop(0)
        os.chdir(root)

if __name__=='__main__': verify(Path(os.environ['TMPDIR']))
