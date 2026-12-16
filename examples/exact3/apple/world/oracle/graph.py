"""Check the imported row modules directly, then exercise the complete ABI join."""
import json,re,shutil
from pathlib import Path

def flatten(text):
    return re.sub(r'^from "[a-z_]+\.lsrk" import .+\n','',text,flags=re.M)

def graph(work,laser,run):
    target=work/'linked'
    target.mkdir(exist_ok=True)
    shutil.copyfile('types.lsrk',target/'types.lsrk')
    entries=[]
    for path in sorted(Path('oracle').glob('*.lsrk')):
        if not path.read_text().startswith('from '): continue
        shutil.copyfile(path.name,target/path.name)
        test='check_'+path.name
        shutil.copyfile(path,target/test)
        entries.append(test)
    assert entries
    data=json.loads(run(laser,'test',*entries,'--json',cwd=target))
    assert data['test_report_version']==2 and data['ok'] and not data['entry_errors']
    assert [r['path'] for r in data['entries']]==entries
    for row in data['entries']:
        assert row['status']=='complete' and row['tests']
        assert all(t['status']=='passed' for t in row['tests'])
    return {r['path']:len(r['tests']) for r in data['entries']}
