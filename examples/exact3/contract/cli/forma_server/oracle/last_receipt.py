"""Audit the two columns matching the single surviving operator change."""
import csv,hashlib,json,os,subprocess,tempfile
from pathlib import Path
from history import stage

def verify(report):
    sweep=report['history_mutations']
    ledger=Path('oracle/last_receipt.json')
    extra=Path('oracle/history_limit.lsrk').read_text()
    key=hashlib.sha256((sweep['hash']+sweep['table_hash']+extra+Path(__file__).read_text()).encode()).hexdigest()
    if ledger.is_file():
        old=json.loads(ledger.read_text())
        if old['hash']==key: return old
    rows=[r for r in csv.DictReader(Path('oracle/mutations/history.tsv').open(),delimiter='\t') if r['result']=='SURVIVED']
    assert len(rows)==sweep['seeded']-sweep['refused']==1
    row=rows[0]
    assert row['was']=='>' and row['became']=='>='
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        w=Path(tmp)
        src=stage(w)+'\n'+extra
        line=row['source']
        assert src.count(line)==1 and line.count('>')==2
        cmd=[os.environ['LASER'],'test','limit.lsrk','--native-timeout-ms','3600000','--json']
        results=[]
        for col in [None]+[i for i,c in enumerate(line) if c=='>']:
            replacement=line if col is None else line[:col]+'>='+line[col+1:]
            (w/'limit.lsrk').write_text(src.replace(line,replacement))
            p=subprocess.run(cmd,cwd=w,capture_output=True,text=True)
            data=json.loads(p.stdout)
            assert not data['entry_errors'] and not data['fuel_exhausted'] and data['entries'][0]['status']=='complete',data
            assert (p.returncode,data['passed'],data['failed'])==((0,1,0) if col is None else (1,0,1)),data
            results.append(dict(column=col,exit=p.returncode,passed=data['passed'],failed=data['failed'],tests=data['entries'][0]['tests']))
    result=dict(hash=key,command=' '.join(['$LASER']+cmd[1:]),arms=data['arms'],results=results,refused=1)
    ledger.write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__':
    print(verify(dict(history_mutations=json.loads(Path('oracle/mutations/history.json').read_text()))))
