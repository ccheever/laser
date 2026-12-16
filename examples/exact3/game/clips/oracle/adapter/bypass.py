"""Seed an early return in each generated binding used by the adapter.
Run this after the stock and integrated suites. No probe is in those suites.
"""
def bypass_check():
    abi=Path(os.environ["LANE_ABI"])
    code=abi.read_text()
    calls=set()
    for file in src.glob("*.rs"):
        calls.update(re.findall(r"\b(?:laser_lane|k)::("+prefix+r"_\w+)\(",file.read_text()))
    assert calls
    probe=here/"oracle/adapter/probe.rs"
    if probe.exists():
        with (src/"lib.rs").open("a") as f:
            f.write("\n#[cfg(test)] mod audit_probe {\n"+probe.read_text()+"\n}\n")
    for entry in sorted(calls):
        # One event per binding per binary. Avoid heap work on the hot path.
        start=re.search(r"(?m)^pub fn "+entry+r"\(.*\) -> Result<.*, LaserError> \{",code)
        assert start,entry
        hook='''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| {
        eprintln!("REACHED ENTRY {}",std::thread::current().name().unwrap_or(""));
        std::env::var("SKIP_K").as_deref()==Ok("ENTRY")
    }) {return Err(LaserError::ContractViolation);}
'''.replace("ENTRY",entry)
        code=code[:start.end()]+hook+code[start.end():]
    abi.write_text(code)
    build=run("cargo","test","--no-run","--locked","--offline","--message-format=json","-p",package,cwd=workspace/"game")
    targets=[json.loads(line) for line in build.stdout.splitlines() if line.startswith("{")]
    tests=[t["executable"] for t in targets if t.get("executable") and t["profile"]["test"]]
    assert tests
    witnesses={}
    passed=set()
    os.environ["SKIP_K"]=""
    # A witness from curves::sample would miss a fallback in Sampled.
    target="audit_probe::cursor_interpolates_named_channel"
    binary=next(path for path in tests if target+": test" in run(path,"--list",cwd=src.parent).stdout)
    good=run(binary,target,"--exact","--nocapture",cwd=src.parent)
    assert "1 passed" in good.stdout and "REACHED gcx_interpolate " in good.stdout
    os.environ["SKIP_K"]="gcx_interpolate"
    bad=run(binary,target,"--exact","--nocapture",cwd=src.parent,allow=True)
    os.environ["SKIP_K"]=""
    assert bad.returncode and "ContractViolation" in bad.stdout and target in bad.stdout
    witnesses["gcx_interpolate"]=target
    evidence["reader_control"]["witness"]=target
    for path in sorted(tests):
        result=run(path,"--nocapture","--test-threads=1",cwd=src.parent,allow=True)
        for test in re.findall(r"(?m)^test (audit_probe::\w+) \.\.\.",result.stdout):
            good=run(path,test,"--exact","--nocapture",cwd=src.parent)
            assert "1 passed" in good.stdout
            passed.add((path,test))
        for entry,test in re.findall(r"REACHED (\w+) ([\w:]+)",result.stdout):
            if entry not in calls or entry in witnesses or test=="main": continue
            if (path,test) not in passed:
                good=run(path,test,"--exact","--nocapture",cwd=src.parent,allow=True)
                if good.returncode or "1 passed" not in good.stdout: continue
                passed.add((path,test))
            os.environ["SKIP_K"]=entry
            bad=run(path,test,"--exact","--nocapture",cwd=src.parent,allow=True)
            os.environ["SKIP_K"]=""
            if bad.returncode and "ContractViolation" in bad.stdout:
                witnesses[entry]=test
        if len(witnesses)==len(calls): break
    missing=sorted(calls-witnesses.keys())
    print("Adapter early returns",len(witnesses),"without a passing witness",missing,flush=True)
    evidence["bypass"]=dict(refused=witnesses,unobserved=missing)
    assert not missing,missing

bypass_check()
