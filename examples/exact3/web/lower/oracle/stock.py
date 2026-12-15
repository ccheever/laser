"""Stock controls share Cargo output but no adapted source or link flags."""
import os,sys,subprocess,re
from pathlib import Path

def stock(work,rust,clean,web=False):
    root=work/'stock'
    if not root.exists():
        import shutil
        shutil.copytree(rust,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (root/'target').mkdir(exist_ok=True)
    runner=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"',RUST_TEST_THREADS='2')
    command=runner+['cargo','test','--offline','--locked','--no-fail-fast','-p']
    if web:
        cases={'authored_data':['snapshot_constant_data_preserves_delivery','every_browser_fixture_script_parses_without_a_browser'],
               'browser_fixture':['counter_closure_ratchet'],
               'dimensions':['plain_lengths_match_the_complete_prior_publications',
                             'regressions::unwritten_child_lengths_keep_their_publications'],
               'draft':['draft_is_emitted_before_publication'],
               'duo_lab_publication':['a_literal_popover_fits_its_byte_ceiling']}
        command+=['exact-static-web']
        for name in cases: command+=['--test',name]
        command+=['--','--exact']+sum(cases.values(),[])
        tag='web-stock'
    else:
        command+=['exact-web-routes-check']
        tag='routes-stock'
    log=work/(tag+'.log')
    with log.open('w') as f:
        p=subprocess.run(command,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    detail=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
    (Path('oracle')/(tag+'.txt')).write_text(re.sub(r'(?m)[ \t]+$', '', clean(detail)))
    if web:
        from batches import discard
        discard(list(cases))
    return dict(command=clean(' '.join(command)),exit=p.returncode,
                summaries=re.findall('test result: [^\n]*',output),
                failures=re.findall(r'(?m)^test (.+) \.\.\. FAILED$',output))

if __name__=='__main__':
    import json
    work=Path(os.environ['TMPDIR'])
    def clean(s):
        return s.replace(str(work),'$TMPDIR').replace(str(Path.cwd().parent),'$WEB').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.environ['HOME'],'$HOME')
    web='web' in sys.argv
    control=stock(work,Path(os.environ['RUST_TREE']),clean,web)
    Path('oracle/web-stock.json' if web else 'oracle/stock.json').write_text(json.dumps(control,indent=2)+'\n')
    print(control)
