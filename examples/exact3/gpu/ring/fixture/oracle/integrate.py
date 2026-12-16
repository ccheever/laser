from adapter.metal import isolate

def integrate():
    global section
    section=report["integration"]={}
    dest=crate/"src/lib.rs"
    original=dest.read_bytes()
    shutil.copyfile("oracle/adapter/lib.rs",dest)
    shutil.copyfile("oracle/adapter/build.rs",crate/"build.rs")
    answer=example("vectors")
    assert answer==Path("oracle/vectors.lsrk").read_text()
    section["adapter_vectors"]=answer.count("pub fn test_")
    result=run("cargo","test",*cargo,"--lib")
    assert "test result: ok." in result
    section["own_tests"]=int(re.search(r"(\d+) passed",result)[1])
    module=link_wasm()
    section["wasm_session"]=run("node","oracle/session.js",module).strip()
    host=platform.system()
    if host!="Darwin":
        section["metal"]="requires macOS"
        return
    # The Metal tests exercise the K case constructor from another crate.
    # A shader-toolchain failure cannot count as a passing dependent.
    cmd=["cargo","test",*cargo,"-p","exact-gpu-metal","--lib","--","--test-threads=1"]
    try:
        output=run(*cmd)
    except RuntimeError as e:
        if 'Metal tool --sdk' not in str(e): raise
        section["metal_build_failure"]=next(line for line in str(e).splitlines() if "Metal tool --sdk" in line).split("failed (")[-1]
        isolate(workspace)
        cmd.insert(-2,"validate::")
        for name in ("validation_tests.rs","serves_tests.rs"):
            f=Path("metal/src")/name
            assert (rust/"gpu"/f).read_bytes()==(workspace/f).read_bytes()
        output=run(*cmd)
        section["metal_scope"]="isolated validation and serves tests"
    assert "stable_draw_state_checks_once_per_pass ... ok" in output
    section["dependent_tests"]=int(re.search(r"(\d+) passed",output)[1])
    # With K bypassed the happy-path draw test must fail.
    s=dest.read_text()
    dest.write_text(s[:s.index("pub fn case(")]+"""pub fn case(_:u32,_:u32,_:u32)->Frame{
        Frame{commands: vec![], bytes: vec![]}
    }""")
    failure=run("cargo","test",*cargo,"-p","exact-gpu-metal","--lib","stable_draw_state_checks_once_per_pass",reject=True)
    assert "stable_draw_state_checks_once_per_pass ... FAILED" in failure
    section["skip_refused"]=True
