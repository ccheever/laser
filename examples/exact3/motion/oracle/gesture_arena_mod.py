from pathlib import Path
import re
from collections import defaultdict


def probe(root,cargo):
    path=root/"src/gesture/arena/mod.rs"
    step=path.with_name("step.rs")
    files=[path.read_text(),step.read_text()]
    files[0]=files[0].replace("pub struct GestureArena {","pub struct GestureArena {\n probe_id: std::cell::Cell<u32>,")
    args={
        "register":"spec_arg(node,&spec,scroll,false)",
        "register_photo_pair":"spec_arg(node,&pan,scroll,clipped)",
        "unregister":"vec![id.0 as u64,now_s.to_bits()]",
        "add_relation":"rel_row(relation).to_vec()",
        "set_node_enabled":"vec![node,enabled as u64]",
        "detach_node":"vec![node]",
        "interrupt_all":"vec![now_s.to_bits()]",
        "advance":"vec![now_s.to_bits()]",
        "step_down":"sample_row(sample,hit_chain)",
        "step":"sample_row(sample,&[])",
        "is_active":"vec![id.0 as u64]",
        "scroll_arbitration":"vec![gesture_id.0 as u64,scroller_axes as u64]",
        "touch_action_for_node":"vec![node]",
    }
    wrappers=[]
    for op,(name,arg) in enumerate(args.items(),1):
        i=int(name.startswith("step"))
        m=re.search(r"pub(?:\(super\))? fn "+name+r"\((.*?)\) -> ([^{]+)\{",files[i],re.S)
        header=m[0]
        files[i]=files[i].replace(header,header.replace("fn "+name,"fn raw_"+name),1)
        params=[p.strip().split(":")[0] for p in m[1].split(",") if p.strip()][1:]
        call="self.raw_"+name+"("+",".join(params)+")"
        before="use arena_probe::*; if nested(){return "+call+";} let args="+arg+"; let answer="+call+";"
        result="Ok((&[][..],0))"
        if op==1:result="answer.as_ref().map(|id|(&[][..],id.0 as u64))"
        if op==2:result="answer.as_ref().map(|(a,b,c)|(&[][..],a.0 as u64 | ((b.0 as u64)<<32)))"
        if op in (3,5,6):result="Ok((&answer[..],0))"
        if op==4:result="answer.as_ref().map(|_|(&[][..],0))"
        if op in (7,8,9,10):result="answer.as_ref().map(|e|(&e[..],0))"
        if op==11:result="Ok((&[][..],answer as u64))"
        if op==12:result="Ok((&[][..],answer.map_or(8,|d|d.allow_simultaneous as u64+2*d.require_scroll_failure as u64+4*d.block_scroll_intercept as u64)))"
        if op==13:result="Ok((&[][..],answer.bits() as u64))"
        wrappers.append("/// Capture calls from outside the arena.\n"+header+before+f"record(self,{op},args,{result});answer"+"}")
    path.write_text(files[0]+'\ninclude!("../../../arena_probe.rs");\n')
    step.write_text(files[1])
    tests=root/"tests/it/gesture"
    cases=(tests/"mod.rs").read_text().split("mod commit;")[0]
    for name in ("program","dsl","commit"):
        cases+="\nmod "+name+" {\n"+(tests/(name+".rs")).read_text()+"\n}\n"
    recorder=Path("oracle/gesture_arena_mod.rs").read_text()
    recorder=recorder.replace("// ROWS",Path("oracle/arena_rows.rs").read_text()+Path("oracle/spec_rows.rs").read_text())
    recorder=recorder.replace("// CASES","mod cases {\n"+cases.replace("exact_motion::","crate::")+"\n}")
    (root/"arena_probe.rs").write_text(recorder+"\nimpl GestureArena{\n"+"\n".join(wrappers)+"\n}")
    log=cargo("gesture_arena_mod","test","--lib","-p","exact-motion","arena_probe::","--","--nocapture","--test-threads=1")
    groups=defaultdict(list)
    for owner,row in re.findall(r"ARENA (\d+) ([a-f0-9]+)",log):
        groups[owner].append(row)
    rows=[]
    for commands in groups.values():
        wide=sum(int(c[8:10],16) in (1,2) for c in commands)>12
        rows.append("0100000001" if wide else "00000000")
        rows.extend(commands)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
