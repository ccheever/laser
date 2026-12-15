import json
import os
import shutil
from pathlib import Path

def generated(work,tree,run):
    shutil.copyfile("oracle/generated.rs",tree/"apple/tool/examples/device_generated.rs")
    shutil.copyfile("oracle/adapter/value.rs",tree/"apple/tool/examples/value.inc")
    rows=Path("oracle/adapter/interactive.rs").read_text()
    (tree/"apple/tool/examples/rows.inc").write_text(rows[rows.index("fn device_set("):rows.index("impl HumanSimulator")]+rows[rows.index("pub fn sort_candidates("):rows.index("pub fn parse_launch_pid(")])
    src=(tree/"apple/tool/src/interactive.rs").read_text()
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
    env=dict(os.environ,DEVICE_ABI=str(work/"abi/devices.rs"))
    run(["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example","device_generated","--","-Copt-level=3","-Lnative="+str(work)],tree,env)
    result=json.loads(run([str(Path(env["CARGO_TARGET_DIR"])/"debug/examples/device_generated")],tree,env))
    assert result["per_entry"]>=1_000_000 and min(result["pin_tags"])>0
    print(result,flush=True)
    return result
