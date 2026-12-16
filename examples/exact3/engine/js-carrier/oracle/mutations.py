"""Run each deliberately wrong implementation against its committed suite."""
from pathlib import Path
import subprocess
from suites import checks,source

changes={
'deadline':[
    ('sub>=ns','sub<=ns'), ('left>5000000','left>5000001'),
    ('return 10','return 17'),('return 12','return 9'),('limit[1]=0','limit[1]=1')],
'account':[
    ('a[i]!=b[i]','a[i]==b[i]'),('return n+1','return n'),('state[2]-=1','state[2]-=0'),
    ('let dropped=state[2]','let dropped=state[0]'),('if op==6: return 3','if op==6: return 7'),
    ('if wait: return 2','if wait: return 0'),('return sent','return not sent'),
    ('let owed=state[2]','let owed=state[1]')],
'carrier':[
    ('runaway==0','runaway==1'),('seconds==0 and ns==0','seconds==0 or ns==0'),
    ('freeze and disable','freeze or disable'),('return entry!=1','return entry==1'),
    ('work[event]+=amount','work[event]+=0'),('if ready: return 4','if ready: return 3'),
    ('if not ok: return 8','if not ok: return 0'),('if not ok: return 4','if not ok: return 1'),
    ('present and not current','present and current'),('and not fetch','and fetch'),
    ('and cached: return 9','and cached: return 1'),('if expired: return 1','if expired: return 0'),
    ('debug and mode!=2','debug and mode==2'),('tag!=8 and tag!=9','tag!=8 or tag!=9'),
    ('if code==2: return 9','if code==2: return 8')],
'messages':[
    ('ns/1000000','ns/1000001'),('if code==10:', 'if code==9:'),
    ('if code==15: return','if code==16: return'),('if code==18: return','if code==19: return')],
'frame':[
    ('fields[1]=key','fields[1]=0'),('if kind==3:', 'if kind==4:'),
    ('if e.code!=0:', 'if e.code==0:'),('if d.value!=as_u64(id):','if d.value==as_u64(id):')]
}

def run(call,work,laser,oracle):
    results={}
    for name,pairs in changes.items():
        v=checks(name)
        src=source([name])
        results[name]=[]
        # Keep the reference code and all tests identical for each edit.
        for before,after in pairs:
            assert src.count(before)==1,(name,before,src.count(before))
            (work/'fault.lsrk').write_text(src.replace(before,after)+'\n'+v)
            call(laser,'build','fault.lsrk','--target=wasm32','--dev','--lean','-o','fault.wasm')
            observed=call('node',oracle/'wasm.js','fault.wasm',str(v.count('fn test_')),'fault')
            assert observed.startswith('refused test_jc_'),(name,observed)
            results[name].append([before,after,observed.strip().split()[1]])
        print(name,len(pairs),'seeded changes rejected',flush=True)
    return results
