"""Check that three ffi.rs callers publish the answers returned by K."""
from pathlib import Path


def check(work, laser, call):
    fixture = Path("oracle/host.rs").read_text().split("#[path")[0]
    fixture += '#[path = "reference_host.rs"] mod reference;\n'
    fixture += 'mod gm_host { include!("abi/native_host.rs"); }\n'
    ffi = (work/"effects/metal/src/ffi.rs").read_text()
    fixture += "mod adapter { use super::*;\n"
    for entry in ["fn native_message(", "pub(super) fn native<", "pub(super) fn error_text("]:
        start = ffi.index(entry)
        fixture += ffi[start:ffi.index("\n}",start)+2]+"\n"
    # Supply the same sysctl completion tuple as the pinned Rust oracle.
    start = ffi.index("    // Read errno", ffi.index("pub(super) fn os_build("))
    fixture += "pub fn build(status:i32, output:[u8;128], len:usize)->Result<Vec<u8>,String>{\n"
    fixture += ffi[start:ffi.index("\n}",start)+2]+"\n}\n"
    path = work/"host_probe.rs"
    path.write_text(fixture+Path("oracle/host_checks.rs").read_text())
    code = (work/"native_host.lsrk").read_text()
    assert code.count('b"Metal ')==2 and code.count("return n\n\nfn gm_join_message")==1
    code = code.replace('b"Metal ', 'b"Probe ').replace(
        "return n\n\nfn gm_join_message", "if count==6: return n-1\n\treturn n\n\nfn gm_join_message")
    challenge = work/"host_alternate.lsrk"
    challenge.write_text(code)
    call([laser,"build",challenge,"--release","--lean","--static-lib",work/"libhost_alternate.a"],
         "host-alternate.log")
    names = ["native", "error_text", "os_build"]
    for key,lib in [("ordinary","native_host"),("alternate","host_alternate")]:
        exe = work/"host_probe"
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic="+lib,"-o",exe],
             "compile-host-"+key+".log")
        call([exe,key,"none"],"probe-host-"+key+".log")
        if key=="alternate":
            for name in names:
                out = call([exe,key,name],"probe-host-"+name+".log",fail=True)
                assert "stock result: "+name in out,out
    return names


def errors(work, laser, call):
    fixture = Path("oracle/errors.rs").read_text()
    # The reference borrows userInfo for a recursive call. K may ask for
    # another node while its parent is still live, so lend an owned copy.
    fixture = fixture.replace("struct NSError {", "#[derive(Clone)]\nstruct NSError {")
    fixture = fixture.replace("fn userInfo(&self) -> &Self {\n        self",
                              "fn userInfo(&self) -> Self {\n        self.clone()")
    ffi = (work/"effects/metal/src/ffi.rs").read_text()
    start = ffi.index("pub(super) fn consumed_payload_refusal(")
    body = ffi[start:ffi.index("\n}", start)+2]
    head = fixture[:fixture.index("fn trace(")]
    head += 'mod gm_errors { include!("abi/native_errors.rs"); }\n'
    head += "mod adapter { use super::*;\n"+body+"\n}\n"
    path = work/"error_probe.rs"
    path.write_text(head+Path("oracle/error_checks.rs").read_text()+fixture[fixture.index("fn wrap("):])
    code = (work/"native_errors.lsrk").read_text()
    assert code.count("if depth==0: return 10")==1
    challenge = work/"errors_alternate.lsrk"
    challenge.write_text(code.replace("if depth==0: return 10", "if depth==0: return 11"))
    call([laser,"build",challenge,"--release","--lean","--static-lib",work/"liberrors_alternate.a"],
         "errors-alternate.log")
    for key,lib in [("ordinary","native_errors"),("alternate","errors_alternate")]:
        exe = work/"error_probe"
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic="+lib,"-o",exe],
             "compile-errors-"+key+".log")
        out = call([exe,key],"probe-errors-"+key+".log")
        assert out==Path("oracle/errors.tsv").read_text()
    out = call([exe,"stock"],"probe-errors-stock.log",fail=True)
    assert "stock result: consumed_payload_refusal" in out,out
    return ["consumed_payload_refusal"]
