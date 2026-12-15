from pathlib import Path
import os,subprocess
src = Path("wire.lsrk").read_text()
for old,new,test in [
    ("0x100000001b3","0x100000001b5","skeleton_id"),
    ("scale=100.0","scale=99.0","format"),
    ("x==237: hi=159","x==237: hi=191","events"),
    ("if i!=0:","if i>1:","events"),
    ("if (word>>24)!=0","if (word>>24)>1","style"),
]:
    assert src.count(old)==1,old
    Path("mut.lsrk").write_text(src.replace(old,new))
    p=subprocess.run([os.environ["LASER"],"test","mut.lsrk"],capture_output=True,text=True)
    assert p.returncode and "FAIL test_sw_"+test in p.stdout+p.stderr, p.stdout+p.stderr
    print("refused",old,"->",new)
