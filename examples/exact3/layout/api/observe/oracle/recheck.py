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
    report={}
    env=dict(os.environ)
    if os.uname().sysname=='Darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    for log in logs:
        if len(sys.argv)>1 and log.stem not in sys.argv[1:]:continue
        rows=list(csv.DictReader(log.open(),delimiter='\t'))
        counts=defaultdict(int)
        attempts=set()
        for entry in rows:
            if entry['result']!='SURVIVED':
                assert entry['result']=='refused'
                counts['initial_refusals']+=1
                continue
            name=entry['file']
            line=int(entry['line'])
            old=entry['was']
            new=entry['became']
            if (name,line,old,new)in {('unfinished.lsrk',10,'32','33'),('state.lsrk',5,'<','<=')}:
                counts['equivalent']+=1
                continue
            file=Path(name).read_text()
            lines=file.splitlines(keepends=True)
            original=lines[line-1]
            recorded=entry['source'].strip()
            # The final wire sends three txn bits instead of one derived boolean.
            if (name,line,old)==('observe.lsrk',154,'e[26]!=0'):
                old='e[26]==1'
                recorded=recorded.replace(entry['was'],old)
            assert original.strip()==recorded,entry
            # kmutate reports a line and text, without a column offset.
            # Try every matching token where the line is ambiguous.
            locs=list(re.finditer(r'(?<!\w)'+re.escape(old)+r'(?!\w)' if old.isalpha() else re.escape(old),original))
            assert locs,entry
            for m in locs:
                key=(name,line,m.start(),old,new)
                if key in attempts:continue
                attempts.add(key)
                lines[line-1]=original[:m.start()]+new+original[m.end():]
                path.write_text(full.replace(file,''.join(lines),1))
                p=subprocess.run([LASER,'test',path,'--json'],env=env,cwd=OUT,capture_output=True,text=True)
                if p.returncode and '"failed"' in p.stdout and json.loads(p.stdout)['failed']:
                    counts['recheck_refused']+=1
                else:
                    print('Investigate',key,p.stdout[-100:],p.stderr[-120:],flush=True)
                    counts['unresolved']+=1
        counts['initial_seeds']=len(rows)
        report[log.stem]=dict(counts)
        print(log.stem,report[log.stem],flush=True)
    (OUT/'rechecked.json').write_text(json.dumps(report,indent=2)+'\n')
    assert not any(x.get('unresolved') for x in report.values())
if __name__=='__main__':main()
