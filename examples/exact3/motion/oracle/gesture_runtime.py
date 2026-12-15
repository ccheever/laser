"""Interpose the private runtime in an isolated Rust test workspace."""
from collections import defaultdict
from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/runtime.rs"
    s=path.read_text().replace('pub struct GestureRuntime {','pub struct GestureRuntime {\n trace: std::cell::Cell<u32>,')
    s=s.replace("fn apply_arena_event(","fn raw_event(").replace("pub fn unregister(","fn raw_unregister(")
    s=s.replace('program.validate()?;','runtime_probe::stage(program.clone(),clipped_photo);program.validate()?;')
    s=s.replace("GestureClause::Recognizer { mut spec, scroll } => {","GestureClause::Recognizer { mut spec, scroll } => {runtime_probe::rec(&spec,scroll);")
    s=s.replace("self.programs.insert(","self.publish_trace(")
    s=s.replace("self.arena.register(","self.arena.stage_trace(").replace(".register_photo_pair(",".trace_pair(")
    s=s.replace("self.arena.unregister(","self.arena.unregister_trace(")
    before,rest=s.split("fn emit_companions(")
    before=re.sub(r'engine(\s*)\.(advance|observe|begin_hold|begin_transform_hold|update_hold|update_transform_hold|end_hold|end_hold_with_fallback)\(',r'engine\1.rt_\2(',before)
    s=before+"fn emit_companions("+rest.replace('engine.observe(','engine.rt_companion(')
    path.write_text(s+'\ninclude!("../../runtime_probe.rs");\n')
    tests=root/"tests/it/gesture"
    cases=(tests/"mod.rs").read_text().split("mod commit;")[0]
    for name in ("program","dsl","commit","reorder"):
        body=(tests/(name+".rs")).read_text()
        if name=="reorder":body=body.replace("mod clipping;","mod clipping{\n"+(tests/"reorder/clipping.rs").read_text()+"\n}")
        cases+="\nmod "+name+" {\n"+body+"\n}\n"
    recorder=Path("oracle/gesture_runtime.rs").read_text()
    rows="\n".join(Path("oracle/"+item+"_rows.rs").read_text() for item in ("runtime","program","spec"))
    recorder=recorder.replace("// ROWS",rows).replace("// CASES","mod cases {\n"+cases.replace("exact_motion::","crate::")+"\n}")
    (root/"runtime_probe.rs").write_text(recorder)
    log=cargo("gesture_runtime","test","--lib","-p","exact-motion","runtime_probe::","--","--nocapture","--test-threads=1")
    groups=defaultdict(list)
    for owner,row in re.findall(r"RUNTIME (\d+) ([a-f0-9]+)",log):
        groups[owner].append(row)
    rows=[]
    for commands in groups.values():
        rows.append("00000000")
        rows.extend(commands)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>100,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
