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
    ('audit A queue','head: MODEL_QUEUE)>=8','head: MODEL_QUEUE)>8'),
    ('audit B multiply','a<17524406870024074036','a<17524406870024074035'),
    ('audit C ticket','m[d+1]==0 or ',''),
    ('audit D addition','if ((a^v)&(delta^v)&MODEL_SIGN)!=0: return false',''),
    ('audit E reset','m[MODEL_NEXT_OWNER]=1\n\tm[MODEL_REV]=0','m[MODEL_REV]=0'),
    ('audit F waited','m[MODEL_TURN]=m[r+12]+index','m[MODEL_TURN]=m[r+12]'),
    ('audit G cascade','state<3: return MODEL_ACCEPTED','state<4: return MODEL_ACCEPTED'),
    ('audit H leading zero','as_u32(m[2])-start>1','as_u32(m[2])-start>99'),
    ('audit I duplicate',' or (seen&(as_u32(1)<<k))!=0',''),
    ('audit J source','0..<3:\n\t\tm[q+3+i]','0..<2:\n\t\tm[q+3+i]'),
    ('audit K order key',' and m[a+4]==key',''),
    ('audit L escape','and e!=116: return as_u64(model_error(edit m:, code: 48))','and e!=116: e=e'),
    ('presented identity',' or owner!=m[e] or kind!=m[e+1]',''),
    ('extension','if model_skip_value(edit m:)==0:','if model_skip_value(edit m:)!=0:'),
    ('session commit','live[i]=m[i]','live[i]=0'),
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
