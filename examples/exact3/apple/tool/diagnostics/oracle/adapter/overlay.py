"""Only rewrite production modules in the scratch tree. Assert the test sources stay intact."""
from pathlib import Path
import os, re, subprocess

base = Path(__file__).resolve().parent
work = Path(os.environ["TMPDIR"])
tree = work/"exact3"
tool = tree/"apple/tool"
reference = Path(os.environ["RUST_TREE"])/"apple/tool/src"

def install():
    src = tool/"src"
    (tool/"build.rs").write_text('''fn main() {
        println!("cargo:rustc-link-search=native={}",std::env::var("DIAG_ROOT").unwrap());
        println!("cargo:rerun-if-changed={}/libdiag.a",std::env::var("DIAG_ROOT").unwrap());
    }''')
    f = (reference/"failure.rs").read_text()
    (src/"failure.rs").write_text(f[:f.index("impl Failure {")] + (base/"failure.rs").read_text() + f[f.index("#[cfg(test)]"):])
    lib = (reference/"lib.rs").read_text()
    (src/"lib.rs").write_text(lib+"\n"+(base/"bridge.rs").read_text())
    for m in ("failure", "lib", "main"):
        path = m+"_tests.rs"
        assert (src/path).read_bytes()==(reference/path).read_bytes()

def test(package,flags,log):
    cmd = ["cargo","test","--offline","--locked","-p",package,*flags]
    env = dict(os.environ,DIAG_ROOT=str(work),DIAG_BINDINGS=str(work/"abi/diagnostics.rs"))
    with (work/log).open("w") as out:
        r = subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    text = (work/log).read_text()
    hits = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",text)
    result = dict(command=" ".join(cmd),status=r.returncode)
    if hits:
        result.update(zip(("passed","failed","ignored","filtered"),map(int,hits[-1])))
    if r.returncode or not hits:
        print(text[-2400:])
    print(result,flush=True)
    return result

if __name__=="__main__":
    install()
    test("exact-apple-tool",["--lib","--","failure::tests::","--test-threads=1"],"failure-tests.log")
    test("exact-session-ios",["--lib","--","pool::tests::","--test-threads=1"],"dependent.log")
