"""Run the default kmutate sample on a fresh copy of a joined viewport."""
import csv,json,os,shutil,subprocess,sys
from pathlib import Path
from collections import Counter

def trial():
    d=Path(os.environ['VP_AUDIT'])
    root=Path(os.environ['VP_ROOT'])
    from pressure import limited
    private=(d/'private.txt').read_text()
    if d.name=='pointer.lsrk':
        private+=limited(Path('pointer.lsrk').read_text())
    private=private.replace('pub fn test_', '@export_abi\npub fn test_')
    src=d/'trial.lsrk'
    src.write_text('\n'.join(Path(p).read_text() for p in (d/'order').read_text().splitlines())+'\n'+private)
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',d/'trial.wasm'],check=True)
    subprocess.run(['node','oracle/wasm.mjs',d/'trial.wasm',str(private.count('@export_abi'))],cwd=root,check=True)

def main(files):
    work=Path(os.environ['TMPDIR'])/'audit'
    results=[]
    from recheck import tests,key,table
    equivalent={key(r) for r in table(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    for f in files:
        d=work/f
        src=d/'src'
        src.mkdir(parents=True,exist_ok=True)
        shutil.copy('order',d)
        for p in Path('order').read_text().splitlines(): shutil.copy(p,src)
        for p in [*Path('vendor/base').glob('*.lsrk'),*Path('vendor/contract').glob('*.lsrk'),Path('../types.lsrk'),Path('oracle/vendor/web/sanitize/sanitize.lsrk')]:
            shutil.copy(p,d)
        from stage import stage
        stage(d)
        from fingerprint import digest
        (d/'private.txt').write_text(tests())
        (d/'inputs.sha256').write_text(digest(d,tests())+'\n')
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$VP_ROOT/oracle/audit.py" trial'
        fast=cmd.replace('audit.py" trial','fast.py"')
        args=['kmutate',src/f,'--root',src,'--max','40','--jobs','1',
              '--fast',fast,'--run',cmd,'--out',d/'faults.tsv']
        env=dict(os.environ,VP_ROOT=str(Path.cwd()),VP_AUDIT=str(d),TMPDIR=str(d))
        with (d/'log').open('w') as log:
            p=subprocess.run(args,env=env,stdout=log,stderr=subprocess.STDOUT)
        print((d/'log').read_text()[-1000:],flush=True)
        assert p.returncode in (0,1) and 'unchanged copy passed' in (d/'log').read_text()
        with (d/'faults.tsv').open() as fp:
            rows=list(csv.DictReader(fp,delimiter='\t'))
        assert len(rows)==40
        results.extend(rows)
    print(Counter(row['result'] for row in results))
    return any(r['result']!='refused' and (r['result']!='SURVIVED' or key(r) not in equivalent) for r in results)

if __name__=='__main__':
    if sys.argv[1:]==['trial']: trial()
    else:
        names=sys.argv[1:]
        if not names or not set(names)<=set(Path('order').read_text().splitlines()):
            sys.exit('Specify the changed implementation file(s)')
        sys.exit(main(names))
