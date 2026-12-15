import json, os, platform, re, subprocess
from pathlib import Path
src=Path(os.environ['src'])
a,b=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',Path('build.log').read_text()).groups())
t=json.loads(Path('tests.json').read_text())
assert t['ok'] and t['passed'] and len(t['arms'])==3
apple=platform.system()=='Darwin'
result=dict(compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
            host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            lean=dict(command="laser build ct.lsrk --release --lean --emit-abi . --static-lib libct.a",approved=a,residual=b-a),
            replay=dict(command='laser test replay.lsrk --json',**t),
            oracle='Apple only, skipped',integration='not run')
if apple:
    result['oracle']=dict(command='cargo build --offline --locked --release -p exact-text-coretext && python3 oracle/link.py oracle/record.rs record && ./record',utf16=int(Path('record.log').read_text().split()[1]))
(src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
if apple:
    table_log = Path('tables.log').read_text().split()
    result['tables']=dict(command='bash oracle/tables.sh',**dict(zip(table_log[::2],map(int,table_log[1::2]))))
(src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
if apple:
    pairs=Path('scalars.log').read_text().split()
    result['shaper']=dict(command='bash oracle/scalars.sh',**dict(zip(pairs[::2],map(int,pairs[1::2]))))
(src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
