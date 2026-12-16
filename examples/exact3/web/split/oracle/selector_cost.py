"""Time the selector with optimized web and plan code in a private copy."""
import json,os,re,shutil,subprocess,sys
from pathlib import Path
from prepare import root,work,view_import

def measure(ev):
    pkg=work/('selector-'+ev['rust_pin'][:12])
    if not pkg.exists():
        import tempfile
        with tempfile.TemporaryDirectory(dir=work) as temp:
            fresh=Path(temp)/'package'
            shutil.copytree(root,fresh,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
            fresh.rename(pkg)
    source=pkg/'web/src/regions/data_arms.rs'
    text=(root/'web/src/regions/data_arms.rs').read_text()
    start=text.index('pub(crate) fn route_test')
    signature=text[start:text.index('{',start)].replace('fn route_test','fn converted_route_test')
    adapter=Path('oracle/adapter')
    import library_cost
    library_cost.install(pkg,adapter)
    body=(adapter/'entries.rs').read_text().split('// data_arms route_test')[1].split('// data_library share')[0]
    source.write_text(text+'\n'+view_import()+(adapter/'selector.rs').read_text()+'\n'+
                      signature+'{'+body+'}\n'+Path('oracle/selector_bench.rs').read_text())
    subprocess.run(['rustc','--edition=2021','--crate-name=split_k','--crate-type=rlib',work/'websplit.rs',
                    '-O','-L',work,'-lstatic=websplit','-o',work/'libsplit_k.rlib'],check=True)
    cmd=['cargo','test','--offline','--locked','--no-run','--message-format=json-render-diagnostics',
         '-p','exact-static-web','--lib']
    for crate in ('exact-static-web','exact-plan'):
        cmd.extend(['--config',f'profile.test.package.{crate}.opt-level=3'])
    log=subprocess.check_output(cmd,cwd=pkg,text=True,env=dict(os.environ,SPLIT_LIB=str(work),
        RUSTC_WRAPPER=str(adapter.resolve()/'wrapper.py')))
    exe,=[m['executable'] for m in map(json.loads,log.splitlines()) if m.get('executable')]
    path=work/'selector-samples'
    with path.open('w') as fp:
        proc=subprocess.Popen([exe,'web_split_selector_cost','--nocapture'],cwd=pkg/'web',stdout=fp,stderr=fp)
        _,status,rss=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert not proc.returncode,path.read_text()[-800:]
    rows=re.findall(r'SPLIT-TIME ([0-9 ]+)',path.read_text())
    assert len(rows)==9 and all(len(r.split())==5 for r in rows)
    result={k:ev[k] for k in ('rustc','compiler_pin','rust_pin','host')}
    result.update(workload='stack-routes',batch=200,command=cmd,rows=rows,
                  columns=['regions','matches','rust_ns','converted_k_ns','borrowed_k_ns'],
                  peak_rss_bytes=rss.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    Path('selector-cost.json').write_text(json.dumps(result,indent=2)+'\n')
    library_cost.measure(exe,pkg,cmd,ev)
