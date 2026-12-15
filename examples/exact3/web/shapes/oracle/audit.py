"""One deterministic sample per production file, with explicit equivalences."""
import csv
import json
import os
from pathlib import Path
import subprocess
import sys
from collections import Counter


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))


def report(paths):
    fields=('file','line','was','became')
    def key(row):
        return tuple(row[f] for f in fields)
    classified={key(row) for row in read(Path('mutation-survivors.tsv')) if row['equivalence']}
    results={}
    errors=[]
    survivors=Counter()
    out=Path('oracle/kmutate')
    out.mkdir(exist_ok=True)
    for src,tsv in paths.items():
        rows=read(tsv)
        lines=Path(src).read_text().splitlines()
        assert rows and len(rows)<=40
        for row in rows:
            assert row['file']==src and lines[int(row['line'])-1].strip()==row['source']
            if row['result']=='SURVIVED':
                survivors[key(row)]+=1
            elif row['result']!='refused':
                errors.append(key(row))
        results[src]=dict(Counter(row['result'] for row in rows))
        (out/tsv.name).write_text(tsv.read_text())
    from survivors import additional
    control,caught=additional(set(survivors)-classified)
    verdict=dict(supplement=control,refused_by_supplement=caught,command='./oracle/audit.sh *.lsrk',seed=41,by_source=results,
                 sampled=sum(sum(x.values()) for x in results.values()),
                 refused=sum(x.get('refused',0) for x in results.values()),
                 equivalent=sum(survivors[k] for k in classified),
                 supplemental_refusals=sum(survivors[k] for k in caught),
                 unexpected=sorted(set(survivors)-classified-set(caught)),errors=errors)
    Path('audit.json').write_text(json.dumps(verdict,indent=2)+'\n')
    if errors or verdict['unexpected'] or classified-set(survivors):
        raise ValueError('Audit results do not match mutation-survivors.tsv. See audit.json')
    assert verdict['sampled']==verdict['refused']+verdict['supplemental_refusals']+verdict['equivalent']
    return verdict


def audit():
    files=sorted(p.name for p in Path('.').glob('*.lsrk'))
    root=Path(os.environ['CARGO_TARGET_DIR'])/'shape-audit'
    paths={file:root/(file+'.tsv') for file in files}
    for path in paths.values():
        path.unlink(missing_ok=True)
    result=subprocess.run(['./oracle/audit.sh',*files])
    if result.returncode not in (0,1):
        raise RuntimeError('kmutate did not complete')
    return report(paths)


if __name__=='__main__':
    print(audit())
