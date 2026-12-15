from pathlib import Path
import subprocess, re
here=Path(__file__).parent
group=here.parent
spec={
    'restarts':('observer',[
        ('s[5]<tick','s[5]>tick'),
        ('arg<s[3]','arg<=s[3]'),
        ('s[at]<=arg','s[at]<arg'),
        ('s[4]==2','s[4]==9'),
        ('s[3]=s[1]','s[3]=s[2]'),
        ('if op!=3: return 0','if op==7: return 0'),
    ]),
    'name_work':('names',[
        ('if cmp<=0: base=mid','if cmp<0: base=mid'),
        ('s[at+2]=value','s[at+2]=value+1'),
        ('s[3]=s[3]+charge','s[3]=s[3]+charge+1'),
        ('if s[4]==1:', 'if s[4]==8:'),
        ('charge=charge+as_u64(remaining)','charge=charge+0'),
        ('or not gd_utf8(name)','or false'),
        ('s[2]=s[2]+h.cost','s[2]=s[2]+0'),
        ('if h.cost>18446744073709551615-s[2]: return 4','if h.cost>18446744073709551615-s[2]: return 1'),
    ]),
    'limit':('limit',[
        ('magnitude>9007199254740991','magnitude>=9007199254740991'),
        ('cap=4096','cap=4097'),('cap=256','cap=255'),
        ('bytes[pos]>1: return 2','bytes[pos]>2: return 2'),
        ('r.node=node','r.node=0'),
        ('if pos!=bytes.len: r.unit_code=2','if pos!=bytes.len: r.unit_code=4'),
    ])
}
def mutate(laser,work,replay):
    refused={}
    for file,(prefix,edits) in spec.items():
        body=(group/(file+'.lsrk')).read_text()
        if file=='name_work': body=(group.parent/'vendor/game/data/text.lsrk').read_text()+body
        if file=='name_work': body+=(here/'name_tests.lsrk').read_text().split('pub fn test_')[0]
        tests=[test for test in re.split(r'(?=^pub fn test_gc_looks_)',replay,flags=re.M)
               if test.startswith('pub fn test_gc_looks_'+prefix)]
        assert tests,file
        refused[file]=[]
        for n,(old,new) in enumerate(edits):
            assert old in body,old
            path=work/'mutant.lsrk'
            path.write_text(body.replace(old,new)+'\n'+'\n'.join(tests))
            p=subprocess.run([laser,'test',path.name],cwd=work,text=True,capture_output=True)
            msg=p.stdout+p.stderr
            (work/f'{file}{n}.log').write_text(msg)
            if not (p.returncode and 'FAIL' in msg and '3-arm parity' in msg):
                raise ValueError((file,old,msg[-1000:]))
            refused[file].append([old,new])
            print('refused',file,n,flush=True)
    return refused
