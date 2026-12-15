import csv
from pathlib import Path

def summarize(tmp):
    path=Path('mutation-results.tsv')
    entries=[]
    for p in sorted(Path.cwd().glob("*.lsrk")):
        with (tmp/(p.stem+'.tsv')).open() as file:
            rows=list(csv.DictReader(file,delimiter='\t'))
        assert rows,p
        for row in rows:
            assert row['source'].strip()==p.read_text().splitlines()[int(row['line'])-1].strip(),row
        entries.extend(rows)
    with path.open('w') as out:
        writer=csv.DictWriter(out,list(entries[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(entries)
    return dict(files=len(set(r['file'] for r in entries)),sampled=len(entries),
        refused=sum(r['result']=='refused' for r in entries),seed=1241)

if __name__=='__main__':
    import os
    print(summarize(Path(os.environ['TMPDIR'])))
