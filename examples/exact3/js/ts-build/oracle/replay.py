from pathlib import Path
import os,shutil,subprocess,json,tempfile
def prepare(d):
    from prepare import schema_debug
    schema_debug(d)
    for f in [*Path('vendor/base/007').glob('*.lsrk'), *Path('.').glob('*.lsrk')]:
        shutil.copy(f,d/f.name)
    body=Path('oracle/env.lsrk').read_text().replace('import ts_insert','import ts_validate, ts_insert')
    body+='\n'+Path('oracle/bounds.lsrk').read_text().split('\n',1)[1]
    (d/'vectors.lsrk').write_text(body)
def replay(d):
    p=subprocess.run([os.environ['LASER'],'test','vectors.lsrk','--json'],cwd=d,stdout=subprocess.PIPE)
    report=json.loads(p.stdout)
    if p.returncode or not report['ok'] or [e['path'] for e in report['entries'] if e['status']=='complete']!=['vectors.lsrk']:
        print(report['failures'][:3], [e['error'] for e in report['entries']])
        raise SystemExit(1)
    assert report['passed']==(d/'vectors.lsrk').read_text().count('fn test_')
    return report
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as work:
        prepare(Path(work))
        print(replay(Path(work))['passed'])
