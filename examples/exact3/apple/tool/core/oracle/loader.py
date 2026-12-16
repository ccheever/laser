"""Exercise the published loader history owner with the real Apple engines."""
from pathlib import Path
import hashlib,json

base=Path("vendor/loader")
def source():
    files=["vendor/engine/api/model.lsrk","common.lsrk","faults.lsrk","loaded.lsrk"]
    expected=json.loads(Path("oracle/loader.json").read_text())
    for name,h in expected.items():
        p=base/name
        ref=Path("../../../loader")/name
        assert hashlib.sha256(p.read_bytes()).hexdigest()==h,name
        if ref.exists(): assert p.read_bytes()==ref.read_bytes(), name
    return Path("vendor/base/text.lsrk").read_text()+"\n"+"\n".join((base/p).read_text() for p in files)

def install(tree):
    loader=tree/"loader"
    lib=loader/"src/lib.rs"
    code=lib.read_text().replace("forbid(unsafe_code)","deny(unsafe_code)")
    lib.write_text(code+'\n#[allow(unsafe_code,unused_imports)] mod k {include!(concat!(env!("CORE_WORK"),"/loaderabi/history.rs"));}\n')
    # Exchange in the stock loader exposes pointer equality. Give K two
    # equivalence classes relative to the queried exchange.
    loaded=(base/"oracle/adapter/loaded.rs").read_text()
    loaded=loaded.replace("e.identity()", "u64::from(e.same(x))").replace("x.identity()", "1")
    (loader/"src/loaded.rs").write_text(loaded)
    script=Path("oracle/adapter/build.rs").read_text().replace("coreport","history").replace("/abi/core.rs","/loaderabi/history.rs")
    (loader/"build.rs").write_text(script)
