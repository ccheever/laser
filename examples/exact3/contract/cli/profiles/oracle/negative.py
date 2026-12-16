"""Compile isolated copies of each fault and require a changed test result."""
from pathlib import Path
import re,csv,os,subprocess,json
import laser_test
from audit import stage,work,laser

def run():
    groups={'orientation':'orientationlock','watch':'watch','terminal':'terminal','picker':'picker',
            'share':'share','columns':'columns','compile':'compile_watch','walk':'walk'}
    names=[]
    for name, old,new in csv.reader(Path('oracle/faults.tsv').open(),delimiter='\t'):
        module=groups[name.split('_')[0]]
        if name in ['picker_hint','picker_route']: module='share'
        if name=='watch_duplicates': module='watch'
        if module not in names:
            names.append(module)
    records=[]
    for module in names:
        # Own separate copies, leaving concurrent mutation audits independent.
        files=stage(module,'seed_')
        impl=(files/(module+'.lsrk')).read_text()
        source=(files/'pre').read_text()+impl+'\n'
        tests=(files/'tests').read_text()
        faults=[]
        for name, old,new in csv.reader(Path('oracle/faults.tsv').open(),delimiter='\t'):
            category=groups[name.split('_')[0]]
            if name in ['picker_hint','picker_route']: category='share'
            if category==module: faults.append((name,old,new))
        # Duplicate only functions on each call path. This keeps each fault
        # isolated and runs their three-arm replays in a single K invocation.
        units=list(re.finditer(r'(?m)^(?:pub )?fn (\w+).*\n(?:[ \t].*\n|\n)*',source+'\n'))
        cases=[s for s in re.split('(?=pub fn test_cli_)',tests) if s.strip()]
        chunks=[source]
        for label,old,new in faults:
            sites=[u for u in units if old in u[0] and (label!="watch_simple_duplicates" or u[1]=="cli_watch_simple")]
            assert len(sites)==1,(label,[(u[1]) for u in sites])
            changed={sites[0][1]}
            while True:
                pattern=r'\b('+'|'.join(sorted(changed))+r')\b'
                callers={u[1] for u in units if re.search(pattern,u[0])}
                if callers<=changed: break
                changed|=callers
            def rename(body):
                return re.sub(pattern,lambda m:m[0]+'_'+label,body)
            for u in units:
                if u[1] in changed:
                    chunks.append(rename(u[0].replace(old,new) if u==sites[0] else u[0]))
            # Each fault must affect at least one actual observation.
            affected=[rename(c).replace('test_cli_profiles_', 'test_cli_'+label+'_') for c in cases if re.search(pattern,c)]
            assert affected,label
            chunks.extend(affected)
        (files/'seed.lsrk').write_text('\n'.join(chunks))
        proc=subprocess.run(laser_test.command(laser,'seed.lsrk'),cwd=files,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        text=proc.stdout
        (work/(module+'-seed.log')).write_text(text+proc.stderr)
        checked=laser_test.report(text,'seed.lsrk',proc.returncode)
        failed=laser_test.witnesses(checked)
        assert len(failed)==checked['failed'],module
        for label,old,new in faults:
            found=[c for c in failed if c.startswith('test_cli_'+label+'_')]
            print(label,len(found),flush=True)
            records.append(dict(name=label,refused=bool(found and proc.returncode),witness=next(iter(found),None)))
        if not failed: print(text[:750],flush=True)
        (work/'seeded.json').write_text(json.dumps(records,indent=2))
    if not all(r['refused'] for r in records): raise SystemExit(1)
if __name__=='__main__':run()
