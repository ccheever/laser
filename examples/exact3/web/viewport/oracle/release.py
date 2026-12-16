"""A separate generated differential for the pointer release pass."""
import hashlib,json,os,shlex,subprocess
from pathlib import Path

def check(work):
    target=Path(os.environ.get('VP_STOCK_TARGET',work/'stock'))
    cargo=['cargo','build','--offline','--locked','-p','exact-plan','--message-format=json']
    stream=subprocess.check_output(cargo,env=dict(os.environ,CARGO_TARGET_DIR=str(target)),
                                   cwd=os.environ['RUST_TREE'],text=True)
    files=[(row['target']['name'],Path(name)) for row in map(json.loads,stream.splitlines())
           if row.get('reason')=='compiler-artifact' for name in row['filenames']]
    lib,=[p for name,p in files if name=='exact_plan' and p.suffix=='.rlib']
    src=work/'release.rs'
    src.write_bytes(Path('oracle/release.rs').read_bytes())
    exe=work/'release'
    args=['rustc','--edition=2021','-O',src,'-L',work,'-lstatic=viewport',
          '--extern','exact_plan='+str(lib),'-o',exe]
    for parent in sorted({p.parent for _,p in files}): args+=['-L','dependency='+str(parent)]
    subprocess.run(args,check=True)
    cases,selected=map(int,subprocess.check_output([exe],text=True).split())
    assert cases>=1_000_000 and 0<selected<6*cases
    subprocess.run([exe,'mark'],check=True,stdout=subprocess.DEVNULL)
    for mode in ('skip','substitute'):
        p=subprocess.run([exe,mode],text=True,capture_output=True)
        assert p.returncode and 'release case 0' in p.stderr,p.stderr[-500:]
    report=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],seed=1879,
        sha256=hashlib.sha256((work/'viewport.lsrk').read_bytes()).hexdigest(),
        harness=hashlib.sha256(src.read_bytes()).hexdigest(),cases=cases,selected=selected,
        refused=['skip','substitute'],commands=[shlex.join(cargo),
        shlex.join(map(str,args)).replace(str(target),'$VP_STOCK_TARGET').replace(str(work),'$TMPDIR')])
    Path('oracle/release.json').write_text(json.dumps(report,indent=2)+'\n')
    return report

if __name__=='__main__': print(check(Path(os.environ['TMPDIR'])))
