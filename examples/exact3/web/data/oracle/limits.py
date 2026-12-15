"""Link the exact-plan artifact from Cargo to the original private diagnostic."""
from pathlib import Path
import json,os,subprocess

def compare(work,rust):
    debug=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    deps=list((debug/'build').rglob('*.rlib'))+list((debug/'deps').glob('*.rlib'))
    plan=max((p for p in deps if p.name.startswith('libexact_plan-')),key=lambda x:x.stat().st_mtime_ns)
    source=(rust/'web/src/list_maximum.rs').read_text()
    original=work/'original_limit.rs'
    original.write_text(source[source.index('pub(crate) fn without_carrier('):source.index('pub(crate) fn visit(')])
    archive=work/'libapi.rlib'
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','api',
        '-L','native='+str(work),'-l','static=webdata',work/'webdata.rs','-o',archive],check=True)
    exe=work/'limit-comparison'
    paths=sorted({p.parent for p in deps} | {p.parent for p in debug.rglob('*.so')})
    subprocess.run(['rustc','--edition=2021','oracle/limits.rs','-o',exe,
        '--extern','api='+str(archive),'--extern','exact_plan='+str(plan),
        *[arg for path in paths for arg in ['-L','dependency='+str(path)]]],
        env=dict(os.environ,ORIGINAL_LIMIT=str(original)),check=True)
    n=int(subprocess.check_output([exe]))
    assert n==432
    (work/'limits.json').write_text(json.dumps({'command':'python3 -B oracle/limits.py','matched':n})+'\n')
    return n

if __name__=='__main__':
    print(compare(Path(os.environ['CARGO_TARGET_DIR'])/'webdata',Path(os.environ['RUST_TREE'])))
