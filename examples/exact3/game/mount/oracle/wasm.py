import os,re,subprocess as sp
from pathlib import Path

def wasm(tmp,source):
    names=re.findall(r'^pub fn (test_\w+)\(',source,re.M)
    assert names
    exports=[]
    for name in names: exports+=["--wasm-export","laser_"+name]
    (tmp/'suite.lsrk').write_text(source)
    cmd=[os.environ['LASER'],"build","suite.lsrk","--target=wasm32","--release","--lean","--wasm-ld-arg","-zstack-size=4194304",*exports,"-o","suite.wasm"]
    result=sp.run(cmd,cwd=tmp,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
    (tmp/"wasm.log").write_text(result.stdout)
    print(result.stdout[:420],flush=True)
    result.check_returncode()
    sp.run(["node",Path(__file__).parent.resolve()/"run.mjs",tmp/"suite.wasm",str(len(names))],check=True)
    return len(names)
