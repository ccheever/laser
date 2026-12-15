from stage import *
import csv, json, sys
def audit(names=()):
    # Work on independent files so each reported location points into the
    # implementation. Concatenate inside each mutation's private directory.
    loc=work/'audit'
    loc.mkdir(exist_ok=True)
    for p in [Path('sources.txt'),*Path('vendor/base').glob('*.lsrk'),*Path('.').glob('*.lsrk')]:
        shutil.copy(p,loc)
    tests=(work/'replay.lsrk').read_text()
    groups={
        'contract':'quote','packet':'ops request','ops':'ops','lines':'small',
        'history':'small history','rows':'small row','param_lines':'param',
        'split':'split','compare':'history','placements':'row','state':'state',
        'diff':'small','requests':'request','selection':'selection',
    }
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat $(cat sources.txt) cases.k > all_tests.lsrk && exec "$LASER" test all_tests.lsrk'
    env=dict(os.environ,TMPDIR=str(work))
    sdks=sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if sdks:env.setdefault('SDKROOT',str(sdks[0]))
    results=[]
    for name in names or Path('sources.txt').read_text().splitlines():
        prefixes=tuple(section+'_' for section in groups[Path(name).stem].split())
        selected=[x for x in tests.split('pub fn test_cli_fe_')[1:] if x.startswith(prefixes)]
        assert selected
        (loc/'cases.k').write_text(''.join('pub fn test_cli_fe_'+x for x in selected)+(here/'guards.lsrk').read_text())
        dest=work/(name+'.tsv')
        args=['kmutate',name,'--root','.','--jobs','1','--max','4','--seed','1','--timeout','180','--out',str(dest),'--run',command]
        result=subprocess.run(args,cwd=loc,env=env,capture_output=True,text=True)
        if result.returncode not in (0,1) or not dest.exists():
            print(result.stdout[-900:],result.stderr[-900:])
            raise RuntimeError(name)
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert rows
        results.extend(rows)
        print(name,len(rows),[r for r in rows if r['result']!='refused'],flush=True)
        (work/'audit.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
if __name__=='__main__': audit(sys.argv[1:])
