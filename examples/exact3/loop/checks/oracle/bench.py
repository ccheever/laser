import json, os, shutil, subprocess, sys, platform

def bench(tree, work, d, run):
    args=["cargo","build","--offline","--locked","--release","-p","regex","--message-format=json"]
    messages=run(args,tree)
    lib=next(p for line in messages.splitlines() if line.startswith('{') for p in json.loads(line).get("filenames",[]) if ("libregex." in p or "libregex-" in p) and p.endswith(".rlib"))
    shutil.copy("oracle/bench.rs",d)
    shutil.copy(tree/"loop/src/checks/substitutes.rs",d)
    shutil.copy(d/"abi/checks.rs",d)
    import pathlib
    deps=set(str(p.parent) for line in messages.splitlines() if line.startswith('{') for p in map(pathlib.Path,json.loads(line).get("filenames",[])) if p.suffix==".rlib")
    run(["rustc","--edition=2021","-O","-Cpanic=abort","bench.rs","--extern",f"regex={lib}","-L",".","-lstatic=checks"]+["-Ldependency="+p for p in sorted(deps)],d)
    samples=[]
    for i in range(7):
        pair={}
        for name in ("k","rust")[::1 if i%2 else -1]:
            r,w=os.pipe()
            pid=os.fork()
            if not pid:
                os.dup2(w,1)
                os.execv(str(d/"bench"),["bench",name])
            os.close(w)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            ns,check=map(int,os.read(r,128).split())
            os.close(r)
            pair[name]=dict(ns=ns,checksum=check,peak_kib=usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1))
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        print(pair,flush=True)
        samples.append(pair)
    return dict(benchmark="runtime substitute scan, 10000 calls x 128 lines",pairs=samples,host=platform.platform(),compiler=os.environ["K_PIN"],rustc=run(["rustc","--version"]).strip())
