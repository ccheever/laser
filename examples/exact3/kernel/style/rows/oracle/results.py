"""Reconcile recorded sweeps against the reasons for equivalent changes."""
import csv
from pathlib import Path
here=Path(__file__).parent

def totals(files):
    with (here.parent/'mutation-survivors.tsv').open() as stream:
        known={(r["file"],r["line"],r["change"]) for r in csv.DictReader(stream,delimiter="\t") if r["reason"]}
    results={}
    seen=set()
    for file in files:
        with (here/Path(file).with_suffix('.sweep')).open() as stream:
            stamp=next(stream).strip()
            rows=list(csv.DictReader(stream,delimiter="\t"))
        assert len(rows)==(39 if file=="palette.lsrk" else 40) and all(r["file"]==file for r in rows),file
        refused=0
        for r in rows:
            if r["result"]=="refused":
                refused+=1
                continue
            assert r["result"]=="SURVIVED",r
            key=(file,r["line"],r["was"]+" becomes "+r["became"])
            if key not in seen: known.remove(key)
            seen.add(key)
        results[file]=dict(stamp=stamp,seeded=len(rows),refused=refused,equivalent=len(rows)-refused)
    assert not known,known
    return results

if __name__=="__main__":
    files=(here.parent/"SOURCES.txt").read_text().splitlines()
    with (here/'sweeps.tsv').open('w') as stream:
        print("file","seeded","refused","equivalent",sep="\t",file=stream)
        for f,r in totals(files).items():
            print(f,r['seeded'],r['refused'],r['equivalent'],sep="\t",file=stream)
