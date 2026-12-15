"""Refuse a targeted source change for each module and audit the sweep ledgers."""
import csv,hashlib
from pathlib import Path

def check(report,program,by_file,probe):
    records={}
    cases={
        'authority':('words[3]=ticket','words[3]=generation'),
        'subscriptions':('previous+1','previous+2'),
        'ibex_carrier':('d[2]==64','d[2]==63'),
        'facts':('bytes>16777216','bytes>=16777216'),
        'replies':('status<300','status<=300'),
        'clock':('if due==2: batch','if due==3: batch'),
        'delivery':('if sample: op=CE_DATA_SAMPLE','if not sample: op=CE_DATA_SAMPLE'),
        'kept':('if forbidden: return 1','if forbidden: return 2'),
    }
    assert set(by_file)==set(cases)
    report['sweeps']=records
    reasons=list(csv.DictReader(Path('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'))
    for module,(old,new) in cases.items():
        body=program(module)
        assert body.count(old)==1,old
        result=probe(body.replace(old,new)+by_file[module],True)
        path=Path('oracle',module+'-mutations.tsv')
        rows=list(csv.DictReader(path.read_text().splitlines(),delimiter='\t'))
        source=Path(module+'.lsrk').read_text().splitlines()
        for row in rows:
            assert row['file']==module+'.lsrk' and row['source']==source[int(row['line'])-1].strip()
            if row['result']=='refused': continue
            assert row['result']=='SURVIVED'
            assert any(r['file']==row['file'] and r['line']==row['line'] and r['reason'] for r in reasons)
        records[module]=dict(cmd='./oracle/sweep.sh '+module,seeded=len(rows),
            refused=sum(r['result']=='refused' for r in rows),targeted=[old,new],failed_tests=result['failed'],
            source=hashlib.sha256(Path(module+'.lsrk').read_bytes()).hexdigest())
