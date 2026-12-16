import json
import os
import shutil
from pathlib import Path

def generated(work,tree,run):
    import check
    examples=tree/"apple/tool/examples"
    tests=tree/"apple/tool/tests/simulator"
    press=(tests/"press.rs").read_text().split("#[test]")[0]
    qual=(tests/"qualification.rs").read_text()
    (examples/"fixture_helpers.inc").write_text(press+qual[qual.index("fn diagnostic"):qual.index("pub(crate) fn qualify")])
    shutil.copyfile("oracle/generated_fixtures.rs",examples/"generated_fixtures.inc")
    library=check.join()+Path("oracle/fixtures.lsrk").read_text().replace("fn at_devices_fixture(","@export_abi\npub fn at_devices_fixture(")
    (work/"generated.lsrk").write_text(library)
    lean=check.build(["generated.lsrk","--lean","--release","--static-lib","libgenerated.a","--emit-abi","abi"])
    shutil.copyfile("oracle/generated.rs",tree/"apple/tool/examples/device_generated.rs")
    shutil.copyfile("oracle/adapter/value.rs",tree/"apple/tool/examples/value.inc")
    rows=Path("oracle/adapter/interactive.rs").read_text()
    (tree/"apple/tool/examples/rows.inc").write_text(rows[rows.index("fn device_set("):rows.index("impl HumanSimulator")]+rows[rows.index("pub fn sort_candidates("):rows.index("pub fn parse_launch_pid(")])
    src=(tree/"apple/tool/src/interactive.rs").read_text()
    installed=src[src.index("pub fn installed_on("):src.index("/// Boot `sim` if shut down")]
    (examples/"installed.inc").write_text(installed)
    pool=src[src.index("pub fn read_pool_udids()"):src.index("/// Enumerate eligible human")]
    body=pool[pool.index("        if path.extension()"):]
    body=body[:body.index("        let Ok(text)")] + body[body.index("        let Ok(value)"):]
    memory=src[src.index('fs::read_to_string(app.join(".exact/simulator"))'):]
    memory=memory[memory.index(".ok()"):memory.index("\n}")]
    (tree/"apple/tool/examples/files.inc").write_text("""
    fn ids_for(files:&[(&std::path::Path,&str)])->BTreeSet<String>{
        let mut ids=BTreeSet::new();
        for &(path,text) in files{
    """+body+"""
    fn remembered(raw:&[u8])->Option<String>{std::str::from_utf8(raw)"""+memory+"}")
    # Observe each successful ranking call beneath the generated adapter.
    abi=(work/"abi/generated.rs").read_text()
    start=abi.index("pub fn at_rank_rows(")
    end=abi.index("    Ok(out_ret)",start)
    assert "LaserError::from_status(st)?;" in abi[start:end]
    counted=work/"counted.rs"
    counted.write_text(abi[:end]+"    crate::RANK_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n"+abi[end:])
    env=dict(os.environ,DEVICE_ABI=str(counted))
    run(["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example","device_generated","--","-Copt-level=3","-Lnative="+str(work)],tree,env)
    result=json.loads(run([str(Path(env["CARGO_TARGET_DIR"])/"debug/examples/device_generated")],tree,env))
    assert result["per_entry"]>=1_000_000 and min(result["pin_tags"])>0
    result["library"]=lean
    print(result,flush=True)
    return result
