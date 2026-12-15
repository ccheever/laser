import os, subprocess, pathlib
cases = [
    ("if stamp>=began: return k","if stamp>=began: return 1","stamps_choose_their_tick"),
]
src = pathlib.Path("host.lsrk").read_text()
for old,new,test in cases:
    assert src.count(old)==1, old
    pathlib.Path("bad.lsrk").write_text(src.replace(old,new))
    p = subprocess.run([os.environ["LASER"],"test","bad.lsrk"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert p.returncode and "FAIL test_gh_"+test in p.stdout, (old,p.stdout)
    print("refused",test)
