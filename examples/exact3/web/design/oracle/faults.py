"""Repeat the five audit faults which used to survive fixed-vector replay."""
from stage import root,work,stage
from replay import cases
import os, subprocess, json

faults=[
    ('N7','if slot<rows.len: bytes-=web_design_parts(rows.at(slot))','if slot<rows.len: bytes-=web_design_parts(item)','store_shrink'),
    ('M3','col-1>src.len-pos','col>src.len-pos','exact_end'),
    ('M11','(src[pos]&192)==128','(src[pos]&192)==192','utf8_boundary'),
    ('M8','for j in 0..<6: len+=as_u64(spans[at+j])','for j in 0..<5: len+=as_u64(spans[at+j])','lookup_last_part'),
    ('M10b','not px and x!=0.0','not px and x>0.0','negative_unitless'),
]

def run():
    tests=stage()+'\n'+'\n'.join(p.read_text() for p in sorted((root/'oracle').glob('audit_*.lsrk')))
    refused={}
    for name,old,new,case in faults:
        assert tests.count(old)==1,name
        path=work/'seeded.lsrk'
        path.write_text(tests.replace(old,new))
        proc=subprocess.run([os.environ['LASER'],'test',path.name,'--json'],cwd=work,text=True,capture_output=True)
        result=json.loads(proc.stdout)
        assert proc.returncode and not result['entry_errors'] and result['entries'][0]['status']=='complete',result
        failed=[f['test'] for f in result['failures']]
        assert 'test_web_design_'+case in failed,(name,failed)
        if name=='N7': assert 'test_web_design_store_grow' in failed,failed
        refused[name]=failed
        print(name,failed,flush=True)
    return refused

if __name__=='__main__': run()
