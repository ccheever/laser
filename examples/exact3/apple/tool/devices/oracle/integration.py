import os
from pathlib import Path
import re
import subprocess

adapter = Path("oracle/adapter")


def install(rust, tree):
    source = rust / "apple/tool/src"
    tool = tree / "apple/tool"
    (tool/"build.rs").write_text('''fn main() {
        let path = std::env::var("DEVICE_LIB").unwrap();
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rerun-if-changed={path}/libdevices.a");
    }''')
    s = (source/"interactive.rs").read_text()
    enum = s[s.index("#[derive(Clone, Debug, PartialEq, Eq)]"):s.index("/// Parse `com.apple")]
    original = s[s.index("#[cfg(test)]"):]
    s = s[:s.index("impl HumanSimulator")] + enum + (adapter/"interactive.rs").read_text() + (adapter/"memory.rs").read_text() + s[s.index("/// Read pool-owned"):]
    assert s.endswith(original)
    s = s.replace("const MIN_IOS_MAJOR: u32 = 16;", "")
    (tool/"src/interactive.rs").write_text(s)
    s = (source/"simulator.rs").read_text()
    s = s[:s.index("pub fn pin()")] + (adapter/"pin.rs").read_text() + s[s.index("#[cfg(test)]"):]
    s=s[:s.index("impl Events {")] + (adapter/"events.rs").read_text() + s[s.index("/// The simulator commands"):]
    s=s[:s.index("    let seconds = if args")] + '    let seconds = u64::from(device_ffi::at_simctl(args.first().unwrap_or(&"").as_bytes()).unwrap());\n' + s[s.index("    simctl_with_limit(args, Duration"):]
    s=s[:s.index("fn wait_for_simctl(")] + (adapter/"wait.rs").read_text() + s[s.index("#[derive(Clone, Copy, serde::Deserialize)]"):]
    for name in ("start", "adopt", "stop"):
        begin=s.index("    pub fn "+name+"(")
        s=s[:begin]+s[s.index("\n    }",begin)+6:]
    s=s[:s.index("pub fn record_lease(")]+(adapter/"leases.rs").read_text()
    s += (adapter/"pids.rs").read_text()
    (tool/"src/simulator.rs").write_text(s)


def check(work, tree, rust, full):
    install(rust,tree)
    env = dict(os.environ, CARGO_TARGET_DIR=str(work/"linked"), DEVICE_ABI=str(work/"abi/devices.rs"), DEVICE_LIB=str(work))
    home = work / "home"
    home.mkdir(exist_ok=True)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    tests = [
        ("modules", "exact-apple-tool", ["--lib","--","interactive::interactive_tests::","simulator::pin_tests::","simulator::tests::"]),
        ("pool", "exact-session-ios", ["--lib","--","pool::tests::"]),
        ("simulator", "exact-apple-tool", ["--test","simulator","--"]),
    ]
    if full:
        tests.extend([("library","exact-apple-tool",["--lib","--"]),("dependent","exact-session-ios",["--lib","--"])])
    results=[]
    for label,package,flags in tests:
        args = ["cargo","test","--offline","--locked","-p",package,*flags,"--test-threads=1"]
        path=work/(label+".log")
        with path.open("w") as f:
            status=subprocess.call(args,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        log=path.read_text()
        hits=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",log)
        result=dict(command=" ".join(args),status=status)
        if hits:
            result.update(zip(("passed","failed","ignored","filtered"),map(int,hits[-1])))
        if not hits or status:
            result["failures"]=[s for s in log.splitlines() if s.endswith(" ... FAILED")]
            result["output"]=log[-1500:].replace(str(work),"$WORK")
        print(result,flush=True)
        results.append(result)
    return results
