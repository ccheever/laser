"""Keep every public input and outcome in order, including repeated calls."""
import hashlib
import lzma
import re
import os
from pathlib import Path
import subprocess
from run import build
from workspace import mirror,method
from adapter.integrate import overlay,binding,OUT,HERE

def observe(work,flags):
    path=work/"layout/api/src/fragment.rs"
    text=path.read_text()
    if flags:
        text=text.replace("[u64; 132]","[u64; 142]").replace("[0; 132]","[0; 142]")
        text=method(text,"update",before="if let Some(d)=self.data.as_mut(){d[132]=0;}",after="""
            let data=self.data.as_ref().unwrap();
            for j in 0..data[132] as usize {
                graph_log(format_args!("release {}",data[133+j]));
                graph_log(format_args!("release ()"));
            }
        """,start=text.index("impl NodeCache {"))
    for name,prefix,inputs in [
        ("insert","FragmentArena","graph_input(&f);"),
        ("retain","FragmentArena",'graph_log(format_args!("retain {}",id.0));'),
        ("release","FragmentArena",'graph_log(format_args!("release {}",id.0));'),
        ("fragment_count","FragmentArena",""),
        ("contains","FragmentArena",'graph_log(format_args!("contains {}",id.0));'),
        ("drain","ReleaseQueue",'graph_log(format_args!("budget {}",limit));'),
        ("is_empty","ReleaseQueue",""),
        ("lookup","NodeCache",'graph_log(format_args!("lookup {solver:?} {kind:?} {key:?}"));'),
        ("store","NodeCache",'graph_log(format_args!("store {solver:?} {kind:?} {id:?}"));'),
        ("store_intrinsic","NodeCache",'graph_log(format_args!("sizes {solver:?} {key:?} {sizes:?}"));'),
        ("intrinsic","NodeCache",'graph_log(format_args!("intrinsic {solver:?} {key:?}"));'),
    ]:
        text=method(text,name,before=inputs+"let answer=(||{",after='})(); graph_log(format_args!("'+name+' {answer:?}")); answer',start=text.index("impl "+prefix+" {"))
    path.write_text(text+"\n"+(HERE/"harvest.rs").read_text())
    log=OUT/(work.name+".txt")
    log.write_text("")
    env={**os.environ,"GRAPH_LOG":str(log),"CARGO_TARGET_DIR":str(OUT/"traces"),"RUSTFLAGS":flags}
    cmd=["cargo","test","--offline","--locked","-p","exact-layout","--test","publication","--test","reuse","--","--test-threads=1"]
    result=subprocess.run(cmd,cwd=work,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if result.returncode:
        print(result.stdout[-3000:])
        result.check_returncode()
    counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored",result.stdout)
    assert len(counts)==cmd.count("--test") and all(int(n)>0 for n in counts)
    return log.read_bytes(),list(map(int,counts))

def instrument():
    folder=OUT/"observed"
    folder.mkdir(exist_ok=True)
    src=folder/"graph_api.lsrk"
    code=(OUT/"graph_api.lsrk").read_text()
    for prefix,value in [("if old.present: return ","old.id"),("let _=","as_u32(data[at+2])")]:
        call=prefix+"la_fragment_arena_release(edit slots:, edit fifo:, id: "+value+")"
        assert code.count(call)==1
        indent="\t" if prefix.startswith("if") else "\t\t\t"
        log="data[133+as_u32(data[132])]=as_u64("+value+")\n"+indent+"data[132]=data[132]+1"
        if prefix.startswith("if"):
            log="if old.present:\n\t\t"+log.replace("\n","\n\t")
        code=code.replace(call,log+"\n"+indent+call)
    src.write_text(code)
    build(src,"native64",["--static-lib",folder/"libgraph.a","--emit-abi",folder])
    return binding(folder)

def harvest():
    stock,stock_counts=observe(mirror("graph_stock"),"")
    adapted,counts=observe(overlay(peers=False),instrument())
    assert counts==stock_counts
    assert stock==adapted,"stock and adapted event streams differ"
    target=Path("oracle/fixtures.xz")
    assert stock==lzma.decompress(target.read_bytes()),"pinned event stream changed"
    lines=stock.splitlines()
    result=dict(fixture_counts=counts,events=len(lines),sha256=hashlib.sha256(stock).hexdigest(),
        tests=sorted({line.split(b"\t")[0].decode() for line in lines}))
    print("Graph observations",len(lines),"from",len(result["tests"]),"tests")
    return result
