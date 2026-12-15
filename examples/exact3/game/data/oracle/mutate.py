"""One independent source edit per case. Require a real test failure."""
from pathlib import Path
import os, subprocess, tempfile
edits = [
    ("rows[p+4]+=1\n\treport.work","rows[p+4]+=2\n\treport.work"), ("defaulted: rows[p+3]+=1","defaulted: rows[p+3]+=2"),
    ("t.code=12\n\t\treturn GD_NONE","t.code=0\n\t\treturn GD_NONE"),("if mode==2: found=p","if mode==1: found=p"),
    ("l==r and not reverse_equal","l==r and reverse_equal"),("nodes[p+1]=nodes[q+1]","nodes[p+1]=0"),
    ("pool[p+2]=0","pool[p+2]=1"), ("items[at]=seq.empty","items[at]=0"),
    ("dst.len>255","dst.len>3"),("row.kind!=2","row.kind==2"), 
    ("src: b\"E0002\"","src: b\"E0003\""),("x: hi, y: lo","x: lo, y: hi"),
    ("if count: why=3","if count: why=2"), ("and word>1","and word>2"),
    ("end-marker-4","end-marker-3"),("return 0x7fc00000","return 0x7fc00001"),("return 0x7ff8000000000000","return 0x7ff8000000000001"),
    ("left-=1","left=0"), ("and (src[i]&192)!=128",""),
    ("if b==237: hi=159","if b==237: hi=191"),
    ("digit+%48","digit+%49"), ("tmp[i]=as_u8(x%10)","tmp[i]=as_u8(x%9)"),
    ("dst[0]=45","dst[0]=43"), ("at:, src: part","at: 0, src: part"),
    ("v.b<<13","v.b<<12"), ("s.c=s.c^255","s.c=s.c^254"),
    ("s.tail=word>>","s.tail=word<<"), ("0x100000001b3","0x100000001b5"),
    ("digit+%87","digit+%86"),
]
with tempfile.TemporaryDirectory(dir=os.environ['LANE_ROOT']+'/scratch') as tmp:
    path=Path(tmp)/'mut.lsrk'
    src=Path(os.environ["S"]+"/private.lsrk").read_text()
    for before, after in edits:
        assert src.count(before)==1,before
        path.write_text(src.replace(before,after))
        p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],capture_output=True,text=True)
        msg=p.stdout+p.stderr
        print(before, p.returncode, msg[:350],flush=True)
        assert p.returncode and "FAIL test_gd_" in msg,msg
        print("refused",repr(before),flush=True)
