"""Run the committed replay through freestanding K. No Rust tree needed."""
from native import join,work,laser,sp
from pathlib import Path
from replay import records
import re,sys
def wasm(suite):
    tests=re.findall(r'^pub fn (test_\w+)',suite,re.M)
    assert tests
    source=re.sub(r'(?m)^(@export_abi\n)?pub fn test_', '@export_abi\npub fn test_',suite)
    f=work/"arm.lsrk"
    f.write_text(source)
    sp.run([laser,"build",f,"--lean","--dev" if "small" in sys.argv else "--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",work/"arm.wasm"],check=True)
    result=sp.check_output(["node","oracle/wasm.mjs",work/"arm.wasm","laser_test_"],text=True,stderr=sp.PIPE,timeout=30)
    assert result.strip()==f"wasm32 {len(tests)} passed",result
    print(result.strip())
    return len(tests)
def corpus():
    return records()+Path("identity.lsrk").read_text()+Path("oracle/negative.lsrk").read_text()
if __name__=="__main__":
    from meta import small
    wasm(join(work,False)+small() if "small" in sys.argv else join(work)+corpus()+small())
