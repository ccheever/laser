from stage import *
import csv, json
def audit():
    # Work on independent files so each reported location points into the
    # implementation. Concatenate inside each mutation's private directory.
    loc=work/'audit'
    loc.mkdir(exist_ok=True)
    for p in [Path('sources.txt'),*Path('vendor/base').glob('*.lsrk'),*Path('.').glob('*.lsrk')]:
        shutil.copy(p,loc)
    tests=(work/'replay.lsrk').read_text()
    (loc/'cases.k').write_text(tests[tests.index('pub fn test_cli_'):])
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat $(cat sources.txt) cases.k > all_tests.lsrk && exec "$LASER" test all_tests.lsrk'
    env=dict(os.environ,TMPDIR=str(work))
    sdks=sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if sdks:env.setdefault('SDKROOT',str(sdks[0]))
    results=[]
    for name in Path('sources.txt').read_text().splitlines():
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
if __name__=='__main__': audit()
