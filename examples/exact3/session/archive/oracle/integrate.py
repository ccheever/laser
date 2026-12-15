"""Install only the archive adapter in an independent scratch workspace."""
import os, re, shutil
from pathlib import Path

def install(ws, work, abi):
    src=ws/"session/src/abandoned.rs"
    original=(Path(os.environ["RUST_TREE"])/"session/src/abandoned.rs").read_text()
    tests=original[original.index("#[cfg(test)]\nmod tests {"):]
    src.write_text(Path("oracle/adapter/store.rs").read_text()+"\n"+tests)
    assert src.read_text().endswith(tests)
    path=src.with_suffix("")
    path.mkdir(exist_ok=True)
    shutil.copyfile("oracle/adapter/values.rs",path/"values.rs")
    # Keep generated unsafe bindings outside the forbid(unsafe_code) session.
    lib=work/"archive-ffi"
    lib.mkdir(exist_ok=True)
    (lib/"Cargo.toml").write_text('[package]\nname="archive-ffi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (lib/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}", std::env::var("ARCHIVE_ABI").unwrap());println!("cargo:rustc-link-lib=static=port");}\n')
    manifest=ws/"session/Cargo.toml"
    toml=(Path(os.environ["RUST_TREE"])/"session/Cargo.toml").read_text()
    manifest.write_text(toml.replace("[dependencies]",'[dependencies]\narchive-ffi = { path = "../../archive-ffi" }'))
    lock=(Path(os.environ["RUST_TREE"])/"Cargo.lock").read_text()
    a=lock.index('[[package]]\nname = "exact-session"')
    b=lock.index("dependencies = [",a)+len("dependencies = [")
    lock=lock[:b]+'\n "archive-ffi",'+lock[b:]
    lock+='\n[[package]]\nname = "archive-ffi"\nversion = "0.1.0"\n'
    (ws/"Cargo.lock").write_text(lock)
    os.environ["ARCHIVE_ABI"]=str(abi)
    os.environ["TMPDIR"]=str(work.parent.parent)
    def hit(m):
        return ('''    if std::env::var("SES_SKIP").as_deref()==Ok("NAME") {
        std::fs::write(std::env::var_os("SES_SENTINEL").unwrap(),"NAME").unwrap();
        return Err(LaserError::ContractViolation);
    }
''' +m[0]+'''
    if st==0 {
        static HIT:std::sync::Once=std::sync::Once::new();
        HIT.call_once(||if let Some(dir)=std::env::var_os("SES_HITS"){
            std::fs::write(std::path::Path::new(&dir).join("NAME"),"").unwrap();
        });
    }''').replace("NAME",m[1])
    code,n=re.subn(r"(?m)^    let st = unsafe \{ laser_(ses_archive_\w+)\(.*$",hit,(abi/"port.rs").read_text())
    assert n>0
    (lib/"lib.rs").write_text(code)
    (ws/"session/examples/harvest.rs").unlink(missing_ok=True)

def suite(run,ws,work,report,quick=False):
    for pkg in ["exact-session","exact-session-host-engine"]:
        path=work/pkg
        if path.exists(): shutil.rmtree(path)
        path.mkdir()
        os.environ["SES_HITS"]=str(path)
        args=["cargo","test","--offline","--locked","-p",pkg]
        if quick: args.extend(["--lib","abandoned::"])
        out=run(*args,cwd=ws)
        (work/(pkg+".log")).write_text(out)
        counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",out)
        calls=sorted(x.name for x in path.iterdir())
        total=sum(int(x) for x,_ in counts)
        print(pkg,total,"passed",calls,flush=True)
        assert total>0 and calls
        report[pkg]=dict(passed=total,ignored=sum(int(x) for _,x in counts),bindings=calls)
        if quick: return
    os.environ.pop("SES_HITS")
