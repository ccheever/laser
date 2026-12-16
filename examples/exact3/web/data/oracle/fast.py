"""Replay the file's subset and preserve both proposed and executable edits."""
import json,os,re,subprocess,sys
from pathlib import Path

target=Path(sys.argv[1])
original=Path(os.environ['WEB_ORIGINAL']).read_text().splitlines()
text=target.read_text()
changes=[[i,line.strip()] for i,line in enumerate(text.splitlines(),1) if line!=original[i-1]]
# kmutate proposes "..<=" at an exclusive range. K has no inclusive
# operator. Spell the same one-past edit with a valid exclusive bound.
if changes and '..<=' in changes[0][1]:
    text,count=re.subn(r'\.\.<=([^:\n]+):',r'..<(\1+1):',text)
    assert count==1
    target.write_text(text)

env=dict(os.environ)
events=Path(env.pop('WEB_AUDIT_LOG'))
p=subprocess.run([sys.executable,'-B','oracle/mutate.py',str(target)],
                 env=env,text=True,capture_output=True)
try:
    record=json.loads(p.stdout)
    assert record['result'] in ('refused','SURVIVED')
    assert p.returncode==int(record['result']=='refused')
except (ValueError,KeyError,AssertionError):
    record=dict(result='build_error')
    with events.with_suffix('.errors').open('a') as stream:
        print(changes,p.stdout,p.stderr,file=stream)
record['changes']=changes
if changes:
    record['actual']=text.splitlines()[changes[0][0]-1].strip()
with events.open('a') as stream:
    print(json.dumps(record),file=stream)
sys.exit(p.returncode)
