"""Only rewrite production modules in the scratch tree. Assert the test sources stay intact."""
from pathlib import Path
import os, re, subprocess, sys

base = Path(__file__).resolve().parent
work = Path(os.environ["TMPDIR"])
tree = work/"exact3"
tool = tree/"apple/tool"
reference = Path(os.environ["RUST_TREE"])/"apple/tool/src"

def install():
    src = tool/"src"
    (tool/"build.rs").write_text('''fn main() {
        println!("cargo:rerun-if-env-changed=DIAG_ROOT");
        println!("cargo:rerun-if-env-changed=DIAG_BINDINGS");
        println!("cargo:rustc-link-search=native={}",std::env::var("DIAG_ROOT").unwrap());
        println!("cargo:rerun-if-changed={}/libdiag.a",std::env::var("DIAG_ROOT").unwrap());
    }''')
    f = (reference/"failure.rs").read_text()
    f=f.replace("ids, Applicability, Class, Diagnostic, Fix, Id, Severity","Class, Diagnostic, Id, Severity").replace("use std::fmt;","use std::fmt;\n#[cfg(test)] use exact_diag::ids;")
    (src/"failure.rs").write_text(f[:f.index("impl Failure {")] + (base/"fields.rs").read_text() + (base/"failure.rs").read_text() + f[f.rindex("#[cfg(test)]"):])
    lib = (reference/"lib.rs").read_text()
    lib=lib.replace("use sha2::{Digest, Sha256};","").replace("use exact_diag::ids;","")
    shared = lib[lib.index("pub const SUITE:"):lib.index("/// Failed qualification")]
    lib = lib[:lib.index("pub fn root()")] + shared + lib[lib.index("#[cfg(test)]"):]
    for module in ("bridge","wire","pieces","effects","cli","process","outcome","requests"):
        lib += "\n" + (base/(module+".rs")).read_text()
    (src/"lib.rs").write_text(lib)
    main = (reference/"main.rs").read_text()
    (src/"main.rs").write_text((base/"main.rs").read_text()+"\n"+main[main.index("#[cfg(test)]"):])
    for m in ("failure", "lib", "main"):
        path = m+"_tests.rs"
        assert (src/path).read_bytes()==(reference/path).read_bytes()

TRACE = """
    if let Some(path) = std::env::var_os("DIAG_TRACE") {
        use std::io::Write;
        let thread = std::thread::current();
        let line = format!("{}\\tNAME{}\\n", thread.name().unwrap_or("main"), MODE);
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap().write_all(line.as_bytes()).unwrap();
    }"""

def traced():
    """The generated bindings, each entry first appending its name (and the
    mode of at_diagnostics) with the calling test's thread to DIAG_TRACE."""
    text=(work/"abi/diagnostics.rs").read_text()
    def inject(m):
        mode='format!(":{}", mode)' if m[3].startswith("mode: u32") else 'String::new()'
        return m[1]+TRACE.replace("NAME",m[2]).replace("MODE",mode)
    out,n=re.subn(r"(pub fn (at_\w+)\(([^\n]*)\) -> Result<\w+, LaserError> \{)",inject,text)
    assert n==text.count("pub fn at_")
    (work/"traced.rs").write_text(out)
    return work/"traced.rs"

def test(package,flags,log,library=work,bindings=work/"abi/diagnostics.rs",trace=None):
    cmd = ["cargo","test","--offline","--locked","-p",package,*flags]
    env = dict(os.environ,DIAG_PROBE_ONLY="1",DIAG_ROOT=str(library),DIAG_BINDINGS=str(bindings))
    # Unix sockets need a path shorter than SUN_LEN; check.sh saves the caller's.
    env["TMPDIR"] = os.environ.get("DIAG_SHORT_TMPDIR") or str(work)
    if trace:
        Path(trace).unlink(missing_ok=True)
        env["DIAG_TRACE"] = str(trace)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    (work/"home").mkdir(exist_ok=True)
    env.update(HOME=str(work/"home"),CLANG_MODULE_CACHE_PATH=str(work/"home/clang"),
               SWIFT_MODULECACHE_PATH=str(work/"home/swift"))
    with (work/log).open("w") as out:
        r = subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    text = (work/log).read_text()
    hits = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",text)
    result = dict(command=" ".join(cmd),status=r.returncode)
    if hits:
        if "--lib" in flags or "--bin" in flags:
            hits=hits[-1:]
        result["suites"]=len(hits)
        result.update(zip(("passed","failed","ignored","filtered"),[sum(map(int,col)) for col in zip(*hits)]))
    if r.returncode:
        result["failures"]=[s for s in text.splitlines() if s.endswith(" ... FAILED")]
        result["summary"]=text.split("failures:")[-1][-1100:]
    if r.returncode or not hits:
        print(text[-2400:])
    if "--test" not in flags:
        print(result,flush=True)
    return result

def integrate():
    install()
    names = []
    for stem, prefix in (("failure","failure::tests::"),("lib","tests::")):
        text = (reference/(stem+"_tests.rs")).read_text()
        for name in re.findall(r"#\[test\]\s*fn (\w+)", text):
            if not sys.platform=="darwin" and "raised_open_file_limit" in name:
                continue
            names.append(prefix+name)
    calls = traced()
    return [test("exact-apple-tool",["--lib","--","--exact",*names,"--test-threads=1"],"failure-tests.log",bindings=calls,trace=work/"trace-lib.tsv"),
            test("exact-apple-tool",["--bin","exact-apple-tool","--","--test-threads=1"],"binary.log",bindings=calls,trace=work/"trace-bin.tsv"),
            test("exact-session-ios",["--lib","--","pool::tests::","exchange_tests::","--test-threads=1"],"pool.log"),
            test("exact-macos",["--no-fail-fast","--","--test-threads=1"],"fullmac.log"),
            test("exact-apple-tool",["--lib","--","--test-threads=1"],"fulltool.log")]

if __name__=="__main__":
    integrate()
