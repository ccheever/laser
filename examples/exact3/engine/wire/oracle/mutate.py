"""Reject each targeted edit on the fixed vectors before trying the full test arms."""
import hashlib, json, os, pathlib, subprocess, sys
name=sys.argv[1]
root=pathlib.Path(os.environ["K_WORK"])
src=(root/name/(name+".lsrk")).read_text()
env=dict(os.environ,CCC_OVERRIDE_OPTIONS="x-fuse-ld=lld",TMPDIR=str(root))
faults=pathlib.Path("oracle/"+name+".txt" if name in ("generator","wide") else "oracle/mutations.txt")
f=root/name/"mutant.lsrk"
listing=f.with_suffix(".sources")
listing.write_text(f.name)
fast=[sys.executable,str(pathlib.Path(__file__).with_name("quick.py").resolve()),listing.name]
f.write_text(src)
subprocess.run(fast,cwd=f.parent,env=env,check=True)
print("Joined input and edits",hashlib.sha256(src.encode()+faults.read_bytes()).hexdigest())
for pair in faults.read_text().splitlines():
    a,b=pair.split(" => ")
    assert a in src,a
    f.write_text(src.replace(a,b,1))
    r=subprocess.run(fast,cwd=f.parent,env=env,capture_output=True,text=True)
    if r.returncode==1 and r.stdout.startswith("laser_test_"):
        print(pair,r.stdout.strip(),flush=True)
        continue
    r=subprocess.run([env["LASER"],"test",str(f),"--target=native64","--json"],env=env,capture_output=True,text=True)
    data=json.loads(r.stdout)
    assert r.returncode and data["failed"] and not data["entry_errors"],(pair,r.stdout[-300:],r.stderr[-300:])
    print(pair,data["failed"],flush=True)
