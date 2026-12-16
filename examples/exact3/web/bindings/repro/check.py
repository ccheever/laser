"""Check whether each requested interface now exists, then show the diagnostic."""
from pathlib import Path
import re,subprocess,os,sys
areas={'bindings':'../derives','members':'../expressions','stops':'../../contract/cli',
       'styles':'../expressions','elide':'../expressions'}
rows=[]
for item,folder in areas.items():
    src=Path('repro',item+'.lsrk')
    name=re.search(r'return (\w+)\(',src.read_text())[1]
    declarations=[str(p) for p in Path(folder).rglob('*.lsrk') if 'oracle' not in p.parts
                  and re.search(r'(?m)^(?:pub )?fn '+name+r'\(',p.read_text())]
    if declarations:
        sys.exit('Review newly available '+name+' in '+str(declarations))
    p=subprocess.run([os.environ['LASER'],'verify',src,'--lean'],text=True,capture_output=True)
    msg=(p.stdout+p.stderr).replace(str(Path.cwd())+'/','').strip()
    if not p.returncode or 'LSR0102' not in msg or name not in msg: sys.exit(msg)
    rows.append(msg)
print('\n'.join(rows))

# A missing input file is a host prerequisite, separate from unresolved
# K operations. Re-evaluate the blocker if the recording is supplied.
main=os.environ.get('EXACT_ROOT_HEIGHT_MAIN')
if main and Path(main).is_file(): sys.exit('Historical control supplied. Run the ignored root_height comparison.')
import json
test=subprocess.run([os.environ['LASER'],'test','repro/root_height.lsrk','--json','--native-timeout-ms','3600000'],text=True,capture_output=True)
if test.returncode: sys.exit(test.stderr+test.stdout[-540:])
result=json.loads(test.stdout)
sys.path.insert(0,'oracle')
from outcomes import require_complete
require_complete(result,Path('repro/root_height.lsrk'))
print('EXACT_ROOT_HEIGHT_MAIN absent, missing-digest case passed on',result['arms'])
