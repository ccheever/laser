"""Check the previous full run's failed cases against the unmodified web crate."""
from pathlib import Path
import json, os, re, shlex, subprocess, sys
from integration import diagnostics, sections, stock_tree, totals

def failures(text):
    # A child process may print between libtest's test name and status.
    result=[]
    for section in sections(text):
        blocks=re.findall(r'^failures:\n((?:    \S+\n)+)\ntest result: FAILED\.',section,re.M)
        if blocks:
            result.extend((section.split()[1],name) for name in blocks[-1].split())
    assert len(result)==totals(text).get('failed',0)
    return sorted(result)

def compare(report,text,cases):
    observed=failures(text)
    report.update(counts=totals(text),requested=len(cases),
                  missing_failures=sorted(set(cases)-set(observed)),
                  extra_failures=sorted(set(observed)-set(cases)))
    Path('oracle/stock-cases.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['counts'],len(report['missing_failures']),len(report['extra_failures']))

def main():
    work=Path(os.environ['CARGO_TARGET_DIR'])/'web_modules'
    root=Path(os.environ['RUST_TREE'])
    stock=stock_tree(work,root)
    cases=failures(Path('oracle/full-linked-failures.txt').read_text())
    assert cases
    targets=sorted({name for name,_ in cases})
    for file in targets:
        assert (stock/'web'/file).read_bytes()==(root/'web'/file).read_bytes()
    cmd=['cargo','test','--offline','--locked','--jobs','1','--no-fail-fast',
         '--manifest-path',str(stock/'Cargo.toml'),'-p','exact-static-web']
    for file in targets:
        cmd+=['--test',Path(file).stem]
    cmd+=['--','--exact',*sorted({t for _,t in cases})]
    env=dict(os.environ,RUST_TEST_THREADS='1',TMPDIR=str(work),
             CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_NET_OFFLINE='true',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    log=work/'stock-cases.log'
    with log.open('w') as out:
        status=subprocess.run(cmd,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
    text=log.read_text()
    report=dict(rust_pin=env['EXACT3_PIN'],command=shlex.join(cmd).replace(str(work),'$TMPDIR'),
                exit=status)
    if status: report['diagnostics']=diagnostics(text,'stock-cases',work,root)
    compare(report,text,cases)
    sys.exit(status)

if __name__=='__main__': main()
