"""Audit the exact group sources using the same vector data as group replay."""
import csv,json,os,sys,subprocess
from collections import Counter
from pathlib import Path
group=Path(sys.argv[1])
out=Path(os.environ["CARGO_TARGET_DIR"])/('forma-audit-'+group.name)
out.mkdir(exist_ok=True,parents=True)
cmd='if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/group.py '+group.name+' mutate'
rows=[]
counts={}
for path in sorted(group.glob("*.lsrk")):
    table=out/(path.stem+'.tsv')
    if not sys.argv[2:] or path.stem in sys.argv[2:]:
        table.unlink(missing_ok=True)
        rc=subprocess.run(["kmutate",path,"--root",".","--run",cmd,"--seed","1","--max","40","--timeout","45","--jobs","1","--out",table]).returncode
        assert rc in (0,1) and table.is_file(),path
    cases=list(csv.DictReader(table.open(),delimiter='\t'))
    assert cases
    lines=path.read_text().splitlines()
    for row in cases:
        assert row['file']==str(path)
        assert lines[int(row['line'])-1].strip()==row['source'].strip()
        del row["seconds"]
    counts[str(path)]=dict(Counter(r["result"] for r in cases))
    rows.extend(cases)
print(counts,flush=True)
def key(row):return tuple(row[x] for x in ("file","line","was","became"))
actual=Counter(key(r) for r in rows if r['result']!='refused')
why=group/'mutation-survivors.tsv'
expected=Counter(key(r) for r in csv.DictReader(why.open(),delimiter='\t') if r['reason']) if why.exists() else Counter()
assert actual==expected,(actual-expected,expected-actual)
with open(group/'oracle/mutation-audit.tsv','w') as f:
    writer=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
(group/'oracle/mutation-audit.json').write_text(json.dumps(counts,indent=2)+'\n')
