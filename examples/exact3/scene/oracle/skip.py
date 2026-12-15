"""Generate early-return mutants of the host bindings used by the direct comparison."""
from pathlib import Path
import re
import sys
import os
import subprocess

src=Path(__file__).parent
probes={
    "reorder::run()":"scene_parse_reorder_drop_payload",
    "grid::run()":"scene_frame scene_update",
    "index::run()":"scene_index_prepare scene_index_finish scene_referring scene_references_end",
    "catalogue::run()":"scene_authored scene_role_error scene_for_image",
    "generated::run()":"scene_encode_exgl scene_decode_exgl scene_decode_exgl64 scene_motion scene_decode_shadow scene_effect_wire",
    "run_trace()":"scene_producer_trace",
    "run_keys()":"scene_table_bit scene_node_key",
}
extra=(src/"probes.rs").read_text()
probes["probe_bindings()"]=" ".join(sorted(set(re.findall(r"ffi::(scene_\w+)",extra))))
if sys.argv[1]=="generate":
    abi=Path("abi/scene.rs").read_text()
    expected=set(re.findall(r"^pub fn (scene_\w+)\(",abi,re.M))
    actual=set(" ".join(probes.values()).split())
    assert actual==expected,actual^expected
    source=(src/"main.rs").read_text()
    source=source[source.index('use exact_scene::*;'):]
    source=re.sub(r'^mod (\w+);',lambda m:f'#[path="{src.resolve()}/{m[1]}.rs"] mod {m[1]};',source,flags=re.M)
    arms=[]
    for call,names in probes.items():
        for name in names.split():
            start=abi.index("pub fn "+name+"(")
            pos=abi.index("{",start)+1
            abi=abi[:pos]+f'\n    if skip("{name}") {{ return Ok(Default::default()); }}'+abi[pos:]
            arms.append(f'"{name}"=>{call},')
    abi=abi.replace('pub mod ffi {','''pub mod ffi {
fn skip(name:&str)->bool{
    static NAME:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    if NAME.get_or_init(||std::env::args().nth(1).unwrap())!=name{return false}
    eprintln!("early return {name}");
    true
}
''',1)
    source=source[:source.index("fn main()")]+'''fn main(){
    match std::env::args().nth(1).unwrap().as_str(){
'''+'\n'.join(arms)+'''
        "clean"=>probe_bindings(),
        _=>panic!("invalid probe")
    }
}
fn run_keys(){
'''+source[source.index("    let mut seed = 41;"):]
    Path("skip.rs").write_text(abi+"\n"+source+"\n"+extra)
else:
    subprocess.run(["./skip","clean"],check=True)
    hits=[]
    for names in probes.values():
        for name in names.split():
            result=subprocess.run(["./skip",name],capture_output=True,timeout=90)
            err=result.stderr.decode(errors="replace")
            log=Path("skip-"+name+".log")
            log.write_text(err)
            assert result.returncode and f"early return {name}" in err and "panicked at" in err,(name,err[-250:])
            hits.append(name)
            print("rejected early return",name,flush=True)
    print(len(hits),"early returns rejected")
