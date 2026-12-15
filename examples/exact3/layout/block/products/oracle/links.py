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
    shim.write_text("""#!/usr/bin/env python3
import os,sys
from pathlib import Path
Path(__file__).with_suffix(".used").touch()
os.environ.pop("RUSTC_WORKSPACE_WRAPPER",None)
os.execvp("cargo",["cargo","--offline","--locked",*sys.argv[1:]])
""")
    shim.chmod(0o755)
    used=shim.with_suffix(".used")
    used.unlink(missing_ok=True)
    driver=tmp/"cargo-env"
    driver.write_text("""#!/usr/bin/env python3
import os,sys
from pathlib import Path
if "paid_by_use" in sys.argv:
    os.environ["CARGO"]=str(Path(__file__).with_name("locked-cargo"))
os.execvp(sys.argv[1],sys.argv[1:])
""")
    driver.chmod(0o755)
    env["RUSTC_WORKSPACE_WRAPPER"]=str(driver)
    original=(work/"Cargo.lock").read_bytes().rstrip()
    mac=sys.platform=="darwin"
    data=run("cargo","test",*flags,"-p","exact-layout-block","--test","paid_by_use","--","--ignored","--test-threads=1","--nocapture",
        cwd=work,env=env,fail=mac,log=label+"-gnu.log")
    assert used.is_file()
    del env['RUSTC_WORKSPACE_WRAPPER']
    assert original==(work/"Cargo.lock").read_bytes().rstrip()
    if mac:
        assert b"-Map=" in data and b"release_link_map_proves_paid_by_use" in data,data[-800:]
        why=run("cargo","rustc",*flags,"--release","-p","exact-layout-block","--example","block_only",
            "--","-C","strip=none","-C","link-arg=-Wl,-Map="+str(target/"unsupported.map"),
            env=env,cwd=work,log=label+"-unsupported.log",fail=True)
        assert b"unknown option" in why and b"-Map=" in why,why[-800:]
    else:assert b"1 passed" in data
    result={}
    for name in [*examples[4:],*examples[:4]]:
        i=examples.index(name)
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
        expected=[True,i in (1,2),i==2,i==3,i!=4,i!=4,i<4]
        assert list(map(bool,counts.values()))==expected,(name,counts)
        if link:assert any("laser_lb_block_frame_call" in s for s in symbols),name
        totals=sections(path) if mac else {}
        if mac:
            for k,present in zip(counts,expected[:6]):
                assert bool(sum(totals.get(k,[])))==present,(name,k,totals)
        result[name]=dict(stdout=stdout,symbols=counts,live_bytes=totals)
    return result

def sections(path):
    # Darwin maps have numeric object indices. Count only live symbols
    # in __TEXT,__text and the two read-only constant/string sections.
    objects={}
    ranges=[]
    text=path.read_text(encoding="latin-1").split("# Dead Stripped Symbols:")[0]
    for i,source in re.findall(r"^\[\s*(\d+)\] (.+)$",text,re.M):
        key=re.search(r"(?:\.|lib)(exact_\w+|lb_native)-",Path(source).name)
        if key:objects[i]=key[1]
    totals={}
    for a,b,section in re.findall(r"^(0x\w+)\s+(0x\w+)\s+__TEXT\s+(__text|__const|__cstring)$",text,re.M):
        ranges.append((int(a,16),int(a,16)+int(b,16),0 if section=="__text" else 1))
    assert len(ranges)==3
    for addr,size,i in re.findall(r"^(0x\w+)\s+(0x\w+)\s+\[\s*(\d+)\]",text,re.M):
        if i in objects:
            for a,b,index in ranges:
                if a<=int(addr,16)<b:
                    totals.setdefault(objects[i],[0,0])[index]+=int(size,16)
    return totals

def exercise(link):
    reference=build("reference",None)
    adapter=build("parity",link)
    assert reference.keys()==adapter.keys()
    work=tmp/"parity"
    env={"RUSTFLAGS":f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"}
    path=work/"layout/block/examples/k_product.rs"
    source=Path("products/oracle/adapter/example.rs").read_text()
    def binary(code):
        path.write_text(code)
        raw=run("cargo","build",*flags,"--release","--target-dir",tmp/"target-parity","-p","exact-layout-block",
            "--example","k_product","--message-format=json-render-diagnostics",env=env,cwd=work,log="host.log")
        exe,=[r["executable"] for r in (json.loads(s) for s in raw.splitlines() if s.startswith(b"{")) if r.get("executable") and r["target"]["name"]=="k_product"]
        return exe
    try:
        exe=binary(source)
        for i,n in enumerate(examples):
            assert adapter[n]["stdout"]==reference[n]["stdout"]==run(exe,i).decode()
        key="assert!(lb_native::lb_product_call(&row,&mut out).unwrap());"
        assert source.count(key)==1
        silent=binary(source.replace(key,""))
        for i in range(len(examples)):
            assert b"missing factory" in run(silent,i,fail=True)
    finally:path.unlink(missing_ok=True)
    return dict(stock=reference,adapter=adapter,matched=examples,bypassed=examples,
                gnu_test="unsupported -Map= option" if sys.platform=="darwin" else "passed")
