import os, subprocess, pathlib
cases = [
    ("bias: f32=0.5","bias: f32=0.75","session_pixels"),
    ("w<=epsilon","w==epsilon","behind"),
    ("rows[5*i]=a.id","rows[5*i]=0","pan"),
    ("half-ny*half","half+half","project"),
    ("return 0.75","return 0.76","scale"),
    ("value>0.0","value>=0.0","bad_scale"),
    ("return 4-level","return 3-level","scale"),
    ("ceiling>15: return 15","ceiling>15: return 30","pressure"),
    ("request=required|optional","request=required","capabilities"),
    ("GH_HAPTIC_NOTIFY_WARNING: u8=5","GH_HAPTIC_NOTIFY_WARNING: u8=4","capabilities"),
    ("if stamp>=began: return k","if stamp>=began: return 1","stamps_choose_their_tick"),
]
src = pathlib.Path("host.lsrk").read_text()
for old,new,test in cases:
    assert src.count(old)==1, old
    pathlib.Path("bad.lsrk").write_text(src.replace(old,new))
    p = subprocess.run([os.environ["LASER"],"test","bad.lsrk"],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert p.returncode and "FAIL test_gh_"+test in p.stdout, (old,p.stdout)
    print("refused",test)
