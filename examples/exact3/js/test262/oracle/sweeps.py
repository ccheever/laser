"""Fingerprint the actual disposable input of a mutation run, before edits."""
from pathlib import Path
from hashlib import sha256
import csv, json, os, sys

def digest(data):
    return sha256(data).hexdigest()

def identify(root, module, pin):
    # Hash the tests and vectors used by the runner, including its join
    # and all vendor inputs. A different pin always yields a new identity.
    def tree(paths):
        files=[(str(p.relative_to(root)),digest(p.read_bytes())) for p in sorted(paths)]
        return digest(json.dumps(files).encode())
    parts=dict(compiler=pin,source=digest((root/(module+'.lsrk')).read_bytes()),
               runner=tree([root/'check.sh',*list((root/'oracle').glob('*.py'))]),
               tests=tree([*(root/'oracle').glob('*.txt'),root/'oracle/paths.tsv']),
               vendor=tree((root/'vendor').rglob('*.lsrk')),
               linked=tree(root.glob('*.lsrk')))
    return dict(**parts,key=digest(json.dumps(parts,sort_keys=True).encode()))

def sample(root,module,table):
    with open(table) as f:
        edits=[row for row in csv.DictReader(f,delimiter='\t') if row['file']==module+'.lsrk']
    source=(root/(module+'.lsrk')).read_text().splitlines()
    for row in edits:
        assert source[int(row['line'])-1].strip()==row['source'],row
    return dict(module=module,edits=len(edits),refused=sum(r['result']=='refused' for r in edits),
                **identify(root,module,os.environ['K_PIN']))

if __name__=='__main__':
    root,name,table=sys.argv[1:]
    print(json.dumps(sample(Path(root),name,table),sort_keys=True))
