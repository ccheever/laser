from pathlib import Path
import os,subprocess
src = Path("wire.lsrk").read_text()
for old,new,test in [
    ("0x100000001b3","0x100000001b5","skeleton_id"),
    ("scale=100.0","scale=99.0","format"),
]:
    assert src.count(old)==1,old
    Path("mut.lsrk").write_text(src.replace(old,new))
    p=subprocess.run([os.environ["LASER"],"test","mut.lsrk"],capture_output=True,text=True)
    assert p.returncode and "FAIL test_sw_"+test in p.stdout+p.stderr, p.stdout+p.stderr
    print("refused",old,"->",new)
