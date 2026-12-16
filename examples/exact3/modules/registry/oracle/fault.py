from pathlib import Path
import json, os, subprocess, sys, tempfile
import join, replay
from traces import test_traces

groups={'codec':['encode','decode'],'main':['main'],'filesystem':['step'],'manifest':['manifest','tier','wave'],'release':['sanitize'],
        'roster':['roster','schemas','support'],'declaration':['prepare','plan']}
ops=groups[sys.argv[1]]
cases=list(replay.cases())
text=join.join()[0]+'\n'+'\n'.join(t for op,t in cases if op in ops).expandtabs(2)
with tempfile.TemporaryDirectory() as tmp:
    Path(tmp,'fault.lsrk').write_text(join.select(text))
    cmd=[os.environ['LASER'],'test','fault.lsrk','--json','--pilot-fuel','1000000000']
    proc=subprocess.run(cmd,cwd=tmp,capture_output=True,text=True)
    result=json.loads(proc.stdout)
    if not result['ok'] or proc.returncode:
        print(proc.stderr[:500],proc.stdout[:600])
        sys.exit(1)
    assert result['passed'] and result['entries'][0]['status']=='complete'
    print(result['passed'],'passed')
