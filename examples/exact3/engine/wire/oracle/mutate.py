import json, os, pathlib, subprocess, sys
root=pathlib.Path(os.environ["K_WORK"])
src=(root/sys.argv[1]/(sys.argv[1]+".lsrk")).read_text()
env=dict(os.environ,CCC_OVERRIDE_OPTIONS="x-fuse-ld=lld",TMPDIR=str(root))
bad=[]
for pair in pathlib.Path("oracle/"+sys.argv[1]+".txt" if sys.argv[1] in ("generator","wide") else "oracle/mutations.txt").read_text().splitlines():
    a,b=pair.split(" => ")
    assert a in src,a
    f=root/sys.argv[1]/"mutant.lsrk"
    f.write_text(src.replace(a,b,1))
    r=subprocess.run([env["LASER"],"test",str(f),"--target=native64","--json"],env=env,capture_output=True,text=True)
    try: n=json.loads(r.stdout)["failed"]
    except (ValueError,KeyError): n=0
    print(pair,n,flush=True)
    if not n: bad.append((pair,r.stdout[-200:],r.stderr[-200:]))
assert not bad,bad
