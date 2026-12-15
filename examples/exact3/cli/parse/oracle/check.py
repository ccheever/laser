from pathlib import Path
import sys,os,json,shutil
sys.path.insert(0,str(Path('oracle').resolve()))
from join import stitch,groups
import run
from parser_cases import line_tests
mode=sys.argv[1] if len(sys.argv)>1 else 'all'
project=Path('parse')
oracle=project/'oracle'
work=run.work
rows=[row for row in groups() if row['group'] in ('manual','parse')]
stitch(work,rows)
body=(work/'joined.lsrk').read_text()
if mode not in ('k','replay'):
    run.report['rustc']=run.run('rustc','--version').strip()
    run.link('../parse/oracle/line.rs','line')
    run.run(work/'line')
    if mode=='capture' and not (oracle/'line.json').exists():
        shutil.copy(work/'line.json',oracle)
    assert (work/'line.json').read_bytes()==(oracle/'line.json').read_bytes()
tests=line_tests(oracle)
run.report['tests']=run.replay(body,tests)
print(run.report['tests'],flush=True)
if mode!='replay':
    run.build(body)
    print(run.report['lean'])
if mode=='all':
    (project/'evidence.json').write_text(json.dumps(run.report,indent=2)+'\n')
shutil.rmtree(work)
