"""Isolate unresolved calls. A provider landing should retire the repro."""
from pathlib import Path
import json,os,re,shutil,subprocess
work=Path(os.environ['TMPDIR'])/'repro'
work.mkdir(exist_ok=True,parents=True)
shutil.copyfile('../types.lsrk',work/'types.lsrk')
providers=set()
for path in Path('..').rglob('*.lsrk'):
    if {'repro','oracle'} & set(path.parts):
        continue
    providers.update(re.findall(r'(?m)^(?:pub )?fn (web_\w+)\(',path.read_text()))
for fixture in sorted(Path('repro').glob('*.lsrk')):
    symbol=re.search(r'return (web_\w+)\(',fixture.read_text())[1]
    assert symbol not in providers, 'Provider landed, recheck '+symbol
    dest=work/fixture.name
    shutil.copyfile(fixture,dest)
    r=subprocess.run([os.environ['LASER'],'check',dest,'--json'],capture_output=True,text=True)
    info=json.loads(r.stdout)
    assert r.returncode and not info['ok'] and len(info['diagnostics'])==1,info
    d=info['diagnostics'][0]
    assert d['code']=='LSR0102' and symbol in d['message'],d
    print(fixture,d['code'],d['message'])
