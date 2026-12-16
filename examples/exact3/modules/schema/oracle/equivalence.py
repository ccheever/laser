"""Recognize only documented, source-specific, behavior-preserving edits."""
import csv
from pathlib import Path
import sys

def reason(row):
    site=row['file']+':'+row['line']
    change=row['was']+' to '+row['became']
    if (site,change,row['source'].strip())==('literals.lsrk:26','< to <=','if size<0: return false'):
        change='size<0 to size<=0'
    elif (site,change,row['source'].strip())==('parse.lsrk:16','>= to >','if p+5>=msg.len:'):
        change='p+5>=msg.len to p+5>msg.len'
    elif (site,change,row['source'].strip())==('toml.lsrk:79','end-at<2 to false','if end-at<2: return result'):
        change='end-at<2 to false'
    elif (site,change,row['source'].strip())==('toml.lsrk:74','< to <=','while result<0 and result>=-4294967296:'):
        change='result<0 to result<=0'
    else:
        return None
    with Path('mutation-survivors.tsv').open() as f:
        for record in csv.DictReader(f,delimiter='\t'):
            if record['file'].split()[0]==site and record['mutation']==change:
                return record['reason']
    return None


if __name__=='__main__':
    with Path(sys.argv[1]).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==int(sys.argv[2])
    survivors=[r for r in rows if r['result']!='refused']
    assert survivors
    for row in survivors:
        assert row['result']=='SURVIVED' and reason(row),row
