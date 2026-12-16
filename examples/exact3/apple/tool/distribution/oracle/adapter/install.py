from pathlib import Path
import re

def install(work,tree,root):
    (work/"transport.rs").write_bytes(Path("oracle/adapter/transport.rs").read_bytes())
    tool=tree/"apple/tool"
    ref=root/"apple/tool"
    for stem in ("auth","delivery"):
        module=Path(f"src/build/{stem}.rs")
        original=(ref/module).read_text()
        tests=original[original.index("#[cfg(test)]\nmod tests"):]
        (tool/module).write_text(Path(f"oracle/adapter/{stem}.rs").read_text()+"\n"+tests)
        assert (tool/module).read_text().endswith(tests)
    for name in ("delivery_simulator","sign_in"):
        path=Path("tests")/f"{name}.rs"
        assert (ref/path).read_bytes()==(tool/path).read_bytes()
    (tool/"build.rs").write_text('''fn main() {
        println!("cargo:rerun-if-env-changed=DIST_LIB");
        println!("cargo:rerun-if-env-changed=DIST_BINDINGS");
        let dir=std::env::var("DIST_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rerun-if-changed={dir}/libdistribution.a");
        println!("cargo:rerun-if-changed={dir}/liblaunch_provider.a");
        println!("cargo:rerun-if-changed={dir}/libmanifest_provider.a");
    }''')
    source=(work/"abi/distribution.rs").read_text()
    source+='\npub mod manifest {\n#[link(name="manifest_provider",kind="static")] unsafe extern "C" {}\n'
    source+=(work/"abi/manifest_provider.rs").read_text()+'\n}\n'
    def trace(m):
        return m[0]+'''\n    if let Some(path)=std::env::var_os("DIST_TRACE") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(f,"NAME").unwrap();
    }'''.replace("NAME",m[1])
    source,count=re.subn(r"pub fn (at_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{",trace,source)
    assert count>0 and count==source.count("\npub fn at_")
    (work/"traced.rs").write_text(source)
