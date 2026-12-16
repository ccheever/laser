"""Replay every named navigation case, including queries in CLI children."""
import gzip, json, os, re, shutil, subprocess
from pathlib import Path
from integration import normalize, sanitize

def index_cases(work,rust,report):
    tree=work/'tree'
    log=(work/'capture.log').read_text()
    binary=tree/re.search(r'Running tests/it/main\.rs \((.*?)\)',log)[1]
    test=Path('contract/cli/tests/it/symbols.rs')
    assert (rust/test).read_bytes()==(tree/test).read_bytes()
    tests=sorted('symbols::'+n for n in re.findall(r'#\[test\]\s*fn (\w+)\(', (rust/test).read_text()))
    saved=gzip.decompress(Path('oracle/capture.jsonl.gz').read_bytes()).decode().splitlines()
    ids={v:i for i,v in enumerate(saved)}
    assert len(ids)==len(saved)
    # The copy made by the harness has its own Cargo binary. Log argv before
    # exec, including help and malformed requests that never reach the library.
    cli=tree/'target/debug/contract'
    original=cli.with_suffix('.case-original')
    assert not original.exists()
    rows={}
    out=work/'named'
    cli.rename(original)
    try:
        shutil.copyfile('oracle/observe_args.py',cli)
        cli.chmod(0o755)
        for test in tests:
            if out.exists(): shutil.rmtree(out)
            out.mkdir()
            env=dict(os.environ,SYMBOL_CAPTURE=str(out),TMPDIR=str(work.parent))
            proc=subprocess.run([binary,'--exact',test],cwd=tree/'contract/cli',env=env,capture_output=True,text=True)
            assert proc.returncode==0 and 'test '+test+' ... ok' in proc.stdout,(test,proc.stdout,proc.stderr)
            args=out/'argv'
            argv=[list(map(sanitize,json.loads(line))) for line in args.read_text().splitlines()] if args.exists() else []
            calls=[]
            for f in out.glob('[0-9]*'):
                for line in f.read_text().splitlines():
                    k,p,links,nested,result=json.loads(line)
                    payload=normalize(p,links,nested if k.endswith('symbols_json') else None,k=='symbol_file_by_file')
                    key=json.dumps([k,list(payload),sanitize(result)],separators=(',',':'))
                    calls.append(ids[key])
            assert any(json.loads(saved[i])[0].endswith('symbols_json') for i in calls),test
            rows[test]=dict(calls=sorted(calls),argv=argv)
    finally:
        original.replace(cli)
    (work/'case-index.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert rows==json.loads(Path('oracle/case-index.json').read_text())
    report['named_replays']=dict(cases=len(rows),calls=sum(len(x['calls']) for x in rows.values()),
                                  commands=sum(len(x['argv']) for x in rows.values()))
