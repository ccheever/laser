"""Independent source edits. A compiler failure or trap is not a kill."""
import os
from pathlib import Path
import subprocess

s=Path(os.environ['S'])
text=(s/'model.lsrk').read_text()
mutations=[
    ('framing','0x100000001b3','0x100000001b5'),
    ('nested path','m[b+2]=m[path]','m[b+2]=0'),
    ('slot compatibility',' and model_same_list(m:, left:, right:)',''),
    ('component command','b" Component "','b" Argument "'),
    ('unicode escape','v=65536+','v=65537+'),
    ('kind name','OneShot|Subscription|','Once|Subscription|'),
    ('struct metadata','ticket|session|generation|owner|kind|','ticket|session|epoch|owner|kind|'),
    ('repair','Drain posted calls','Lose posted calls'),
    ('schedule header','b"exact-schedule 2"','b"exact-schedule 3"'),
    ('trace header','b"exact-trace 2\\n"','b"exact-trace 3\\n"'),
    ('request history','b"exact-requests 2\\n"','b"exact-requests 3\\n"'),
    ('checkpoint validation','or model_find(m:, head: d+5, key: m[p+4])==0',''),
    ('checkpoint version','b"exact-durable 2"','b"exact-durable 3"'),
    ('decimal width','if width==16: limit=65535','if width==16: limit=65536'),
    ('utf8 validation','if c<194 or c>244','if c<194 or c>239'),
    ('nested trace','if m[r+7]!=0:', 'if m[r+7]==MODEL_MAX:'),
    ('counter refusal','if a<MODEL_SIGN and a>922337203685477580:', 'if a<MODEL_SIGN and a>22222222:'),
    ('owner shape','k==2 and (kind==2 or kind==3)','k==2 and kind==3'),
]
for i,(name,old,new) in enumerate(mutations):
    assert old in text, old
    src=s/'mutant.lsrk'
    src.write_text(text.replace(old,new))
    wasm=s/'mutant.wasm'
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',wasm],stdout=subprocess.DEVNULL,check=True)
    p=subprocess.run(['node','oracle/wasm.js',wasm],capture_output=True,text=True)
    assert p.returncode and 'ERR_ASSERTION' in p.stderr,(name,p.stdout,p.stderr[:200])
    print('refused',name,flush=True)
