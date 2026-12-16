"""Reapply each formerly surviving fault to the final tests, including ambiguous columns."""
import csv
from collections import defaultdict
from check import *
def main():
    path=OUT/'recheck.lsrk'
    src=source()
    tests(src)
    full=(OUT/'replay.lsrk').read_text()
    logs=sorted(Path('oracle/sweeps').glob('*.tsv'))
    with open('mutation-survivors.tsv') as f:
        equivalent={(r['file'],int(r['line']),r['was'],r['became'])
                    for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip()}
    report={}
    env=dict(os.environ)
    if os.uname().sysname=='Darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    for log in logs:
        if len(sys.argv)>1 and log.stem not in sys.argv[1:]:continue
        rows=list(csv.DictReader(log.open(),delimiter='\t'))
        counts=defaultdict(int)
        attempts=set()
        for entry in rows:
            if entry['result']=='refused':
                counts['initial_refusals']+=1
                continue
            assert entry['result'] in ('SURVIVED','timeout')
            if entry['result']=='timeout':counts['initial_timeouts']+=1
            name=entry['file']
            line=int(entry['line'])
            old=entry['was']
            new=entry['became']
            file=Path(name).read_text()
            lines=file.splitlines(keepends=True)
            original=lines[line-1]
            recorded=entry['source'].strip()
            assert original.strip()==recorded,entry
            allowed=(name,line,old,new) in equivalent
            # kmutate reports a line and text, without a column offset.
            # Try every matching token where the line is ambiguous.
            locs=list(re.finditer(r'(?<!\w)'+re.escape(old)+r'(?!\w)' if old.isalpha() else re.escape(old),original))
            assert locs,entry
            for m in locs:
                key=(name,line,m.start(),old,new)
                if key in attempts:continue
                attempts.add(key)
                lines[line-1]=original[:m.start()]+new+original[m.end():]
                changed=''.join(lines)
                body=file
                if name=='saved.lsrk':
                    body=file.split('\n\n',1)[1]
                    changed=changed.split('\n\n',1)[1]
                assert full.count(body)==1,name
                path.write_text(full.replace(body,changed,1))
                p=subprocess.run([LASER,'test',path,'--json'],env=env,cwd=OUT,capture_output=True,text=True)
                if p.returncode and '"failed"' in p.stdout and json.loads(p.stdout)['failed']:
                    counts['recheck_refused']+=1
                elif allowed and not p.returncode and json.loads(p.stdout)['ok']:
                    counts['equivalent']+=1
                else:
                    print('Investigate',key,p.stdout[-100:],p.stderr[-120:],flush=True)
                    counts['unresolved']+=1
        counts['initial_seeds']=len(rows)
        report[log.stem]=dict(counts)
        print(log.stem,report[log.stem],flush=True)
    (OUT/'rechecked.json').write_text(json.dumps(report,indent=2)+'\n')
    assert not any(x.get('unresolved') for x in report.values())
if __name__=='__main__':main()
