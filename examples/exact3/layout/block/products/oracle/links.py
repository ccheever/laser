from run import *
import sys
examples=["block_only","block_and_flex","full_layout","with_columns","block_without_inline","text_only"]

def build(label,link):
    work=workspace(label)
    target=tmp/("target-"+label)
    target.mkdir(exist_ok=True)
    env={"CARGO_TARGET_DIR":str(target),"CARGO_NET_OFFLINE":"true"}
    if link:env["RUSTFLAGS"]=f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"
    shim=tmp/"locked-cargo"
    shim.write_text("#!/usr/bin/env python3\nimport os,sys\nos.execvp('cargo',['cargo','--offline','--locked',*sys.argv[1:]])\n")
    shim.chmod(0o755)
    env["CARGO"]=str(shim)
    original=(work/"Cargo.lock").read_bytes().rstrip()
    mac=sys.platform=="darwin"
    data=run("cargo","test",*flags,"-p","exact-layout-block","--test","paid_by_use","--","--ignored","--test-threads=1","--nocapture",
        cwd=work,env=env,fail=mac,log=label+"-gnu.log")
    assert original==(work/"Cargo.lock").read_bytes().rstrip()
    if mac:
        assert b"-Map=" in data and b"release_link_map_proves_paid_by_use" in data,data[-800:]
        why=run("cargo","rustc",*flags,"--release","-p","exact-layout-block","--example","block_only",
            "--","-C","strip=none","-C","link-arg=-Wl,-Map="+str(target/"unsupported.map"),
            env=env,cwd=work,log=label+"-unsupported.log",fail=True)
        assert b"unknown option" in why and b"-Map=" in why,why[-800:]
    else:assert b"1 passed" in data
    result={}
    for i,name in enumerate(examples):
        path=target/(name+".map")
        arg="-Wl,"+("-map," if mac else "-Map=")+str(path)
        raw=run("cargo","rustc",*flags,"--release","-p","exact-layout-block","--message-format=json-render-diagnostics","--example",name,
            "--","-C","strip=none","-C","link-arg="+arg,env=env,cwd=work,log=label+"-"+name+".log")
        exe,=[r["executable"] for r in (json.loads(s) for s in raw.splitlines() if s.startswith(b"{")) if r.get("executable") and r["target"]["name"]==name]
        stdout=run(exe).decode()
        assert path.stat().st_size
        symbols=run("llvm-nm" if mac else "nm","--defined-only","--demangle",exe,log=label+"-"+name+".nm").decode().splitlines()
        counts={k:sum(k+"::" in s for s in symbols) for k in ("exact_layout_block","exact_layout_flex","exact_layout_grid","exact_layout_columns","exact_text","exact_text_tables")}
        counts["lookahead"]=sum("exact_layout_block::lookahead::" in s or "LookAhead" in s for s in symbols)
        print(name,stdout.strip(),counts,flush=True)
        result[name]=dict(stdout=stdout,symbols=counts)
    return result
