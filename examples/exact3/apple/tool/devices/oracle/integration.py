import os
import json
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
    s = s[:s.index("impl HumanSimulator")] + enum + (adapter/"interactive.rs").read_text() + (adapter/"memory.rs").read_text() + (adapter/"human.rs").read_text() + original
    assert s.endswith(original)
    s = s.replace("const MIN_IOS_MAJOR: u32 = 16;", "").replace("use serde_json::Value;", "")
    s=s.replace("use serde::{Deserialize, Serialize};","").replace(", Serialize, Deserialize","")
    (tool/"src/interactive.rs").write_text(s)
    s = (source/"simulator.rs").read_text()
    s = s[:s.index("pub fn pin()")] + (adapter/"pin.rs").read_text() + s[s.index("#[cfg(test)]"):]
    s=s[:s.index("/// The app\'s entry events")]+s[s.index("/// One event observed"):]
    s=s[:s.index("impl Events {")] + (adapter/"events.rs").read_text() + s[s.index("/// The simulator commands"):]
    s=s[:s.index("    let seconds = if args")] + '    let seconds = u64::from(device_ffi::at_simctl(args.first().unwrap_or(&"").as_bytes()).unwrap());\n' + s[s.index("    simctl_with_limit(args, Duration"):]
    s=s[:s.index("fn wait_for_simctl(")] + (adapter/"wait.rs").read_text() + s[s.index("#[derive(Clone, Copy, serde::Deserialize)]"):]
    # Keep the borrowed-device environment lookup, the native log
    # pipe and its producer thread. The remaining methods use the ABI.
    original = s[s.index("pub struct Simulator {"):s.index("    pub fn create()")]
    original += s[s.index("    fn unbooted("):s.index("    fn create_device(")]
    original += s[s.index("    pub fn events("):s.index("        let mut child = tool_command",s.index("    pub fn events("))]
    original += '''        let mut d=vec![0;self.id.len()+512];
        let n=device_ffi::at_simulator_events(self.id.as_bytes(),&mut d).unwrap();
        let mut child=tool_command("xcrun").args(command_args(&d,n)?)
'''
    original += s[s.index("            .stdout(Stdio::piped())",s.index("    pub fn events(")):s.index("        let until = Instant::now() + Duration::from_secs(15)")]+"        wait_for_filter(events)\n    }\n}\n"
    original=original.replace("    pin: SimulatorPin<'static>,\n", "").replace("            pin,\n", "")
    original=original.replace("owns_device: bool,", "owner: [u32; 6],").replace("owns_device: false,", "owner: [0; 6],")
    original=original.replace("Events { child, lines }", "Events::from_stream(child, lines)")
    s=s.replace("pub struct Events {", "pub struct Events {\n    stream: [u64; 18],")
    original=original.replace("Mutex<Vec<PathBuf>>", "Mutex<Vec<u8>>")
    original=original.replace("let selection = pin.validate(&simctl(INVENTORY_ARGS)?)?;", """let mut d=[0;128];
        let n=device_ffi::at_inventory_args(&mut d).unwrap();
        let selection=pin.validate(&simctl(&command_args(&d,n)?)?)?;
        let (name,len)=operation(11,"",session);
        let name=String::from_utf8(name[..len as usize].to_vec()).unwrap();""").replace('name: format!("exact3-{session}"),','name,')
    original=original[:original.index("let raw = simctl(")]+"""let (buf,n)=operation(0,"","");
                let raw=simctl(&command_args(&buf,n)?)?;
                pin.booted_bytes(raw.as_bytes(), &id)?;
                """+original[original.index("id\n            }\n            None"):]
    s=s[:s.index("/// Delete a device")]+original
    s=s.replace("Clone, Copy, serde::Deserialize","Clone, Copy")
    for name,value in re.findall(r'const at_devices_(runtime|type): Slice\[u8\]=b(".*")',Path("pin.lsrk").read_text()):
        s=s.replace("DEVICE_"+name.upper(),value)
    s=s[:s.index("let path = std::env::temp_dir().join(format!")] + """
        let path=std::env::temp_dir().join(message(18,&[&std::process::id().to_string(),&format!("{thread:?}"),&stamp.to_string(),stream]));
        """+s[s.index("let file = fs::OpenOptions::new()"):]
    for tag,template in enumerate(["capture simctl {stage}: {e}","unlink simctl {stage} capture: {e}",
                                   "cannot start simctl {stage}: {e}; check Xcode","read simctl {stage}: {e}"],5):
        source='format!("'+template+'")'
        assert source in s
        s=s.replace(source,f'message({tag},&[stage,&e.to_string()])')
    s=s.replace('format!("EXACT_TEST_BOOTED_SIMULATOR: {error}")','message(14,&[&error.to_string()])')
    s=s.replace("let status = wait_for_simctl(&mut child, stage, limit)?;", "let mut job=[0;27]; let status = wait_command(&mut child, stage, limit, &mut job)?;")
    s=s[:s.index("    let stdout = read(&mut stdout)?;")]+"""
    let mut captures=[Vec::new(),Vec::new()];
    let files=[&mut stdout,&mut stderr];
    while matches!(job[23], 2 | 3) {
        let slot=job[23] as usize-2;
        captures[slot]=read(files[slot])?;
        let phase=device_ffi::at_devices_capture(&mut job,1,0,slot as u32).unwrap();
        assert!(matches!(phase,3|5));
    }
    let stdout=&captures[job[24] as usize];
    if job[26]!=0 {
        return Err(Failure::Internal(message(0,&[stage,&status.to_string(),&output(stdout,false),&output(&captures[job[25] as usize],false)])));
    }
    Ok(output(stdout,true))
}

"""+s[s.index("#[cfg(test)]\nfn wait_for_simctl("):]
    for name in ("diagnostics", "value", "lifecycle", "pids", "commands", "leases"):
        s += (adapter/(name+".rs")).read_text()
    (tool/"src/simulator.rs").write_text(s)


def linked_env(work):
    env = dict(os.environ, CARGO_TARGET_DIR=str(work/"linked"), DEVICE_ABI=str(work/"abi/devices.rs"), DEVICE_LIB=str(work))
    home = work / "home"
    home.mkdir(exist_ok=True)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    return env


def check(work, tree, rust, full, stock=None):
    install(rust,tree)
    env=linked_env(work)
    tests = [
        ("modules", "exact-apple-tool", ["--lib","--","interactive::interactive_tests::","simulator::pin_tests::","simulator::tests::"]),
        ("pool", "exact-session-ios", ["--lib","--","pool::tests::"]),
        ("simulator", "exact-apple-tool", ["--test","simulator","--"]),
    ]
    if full:
        tests.extend([("library","exact-apple-tool",["--lib","--"]),("dependent","exact-session-ios",["--lib","--"])])
    results=[]
    if stock:
        from traces import traces, expected_traces
        import probe
        expected=expected_traces()
        for name,src,environ in (("stock",stock,os.environ.copy()),("linked",tree,env)):
            actual,refused,replaced=traces(work,src,environ)
            diff=[k for k in sorted(expected.keys()|actual.keys()) if expected.get(k)!=actual.get(k)]
            item=dict(command="cargo build --offline --locked -p exact-apple-tool --example device_trace",
                      run="oracle/traces.py",bypasses=refused,refused=len(refused),replacements=replaced,replaced=len(replaced),entries=len(probe.entries(src)) if name=="linked" else 0,target=name,status=int(bool(diff)),failed=len(diff),
                      passed=len(actual)-len(diff),failures=diff,calls=sum(len(v["calls"]) for v in actual.values()))
            print(item,flush=True)
            results.append(item)
        tests.extend([("control-library","exact-apple-tool",["--lib","--"]),
                      ("control-dependent","exact-session-ios",["--lib","--"])])
    for label,package,flags in tests:
        args = ["cargo","test","--offline","--locked","-p",package,*flags,"--test-threads=1"]
        if label in ("library","control-library"):
            args.extend(["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"])
        path=work/(label+".log")
        with path.open("w") as f:
            control=label.startswith("control")
            run_env=env
            if control:
                run_env=dict(env,CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"])
                run_env.pop("DEVICE_ABI")
                run_env.pop("DEVICE_LIB")
            status=subprocess.call(args,cwd=stock if control else tree,env=run_env,stdout=f,stderr=subprocess.STDOUT)
        log=path.read_text()
        hits=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",log)
        result=dict(suite=label,command=" ".join(args),target="stock" if control else "linked",status=status)
        if label in ("library","control-library"):
            result["excluded"]="The signal test targets PID 1, outside this lane."
        if hits:
            result.update(zip(("passed","failed","ignored","filtered"),map(int,hits[-1])))
        if not hits or status:
            result["failures"]=[s for s in log.splitlines() if s.endswith(" ... FAILED")]
            result["output"]=failure_tail(log,work)
        print(result,flush=True)
        results.append(result)
    return results

def failure_tail(log,work):
    tail=log[-1800:].replace(str(work),"$WORK")
    tail=tail.replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    return re.sub(r"(ex-ios-compile-replace-|\()\d+",r"\1PID",tail)

def parity(results):
    suites={r["suite"]:r for r in results if "suite" in r}
    for item in results:
        name=item.get("suite","")
        if not name:
            if item["status"] or not item["passed"]: return False
            continue
        if not item.get("passed"): return False
        if item["status"] and (item["status"]!=101 or not item.get("failures") or
                               len(item["failures"])!=item["failed"]): return False
        if name.startswith("control-"): continue
        control=suites.get("control-"+name)
        if control is None:
            if item["status"]: return False
            continue
        for field in ("status","passed","failed","ignored","filtered"):
            if item[field]!=control[field]: return False
        if sorted(item.get("failures",[]))!=sorted(control.get("failures",[])): return False
    return True
