"""Trace original reorder methods, including engine requests and viewport answers."""
from pathlib import Path
import re
from collections import defaultdict


def probe(root,cargo):
    path=root/"src/gesture/reorder/mod.rs"
    helpers=path.with_name("helpers.rs")
    a11y=path.with_name("a11y.rs")
    for p in (path,helpers):
        s=re.sub(r"engine\.(remove|advance|observe|frame|snap|set_transitions)\(",r"engine.rec_\1(",p.read_text())
        if p==helpers:s=s.replace("engine.value(","engine.rec_value(")
        p.write_text(s)
    files=[path.read_text(),a11y.read_text()]
    files[0]=files[0].replace("pub struct ReorderSession {","pub struct ReorderSession {\n trace:reorder_probe::TraceId,")
    commands={
        0:("sync_lists",""),
        1:("step_pointer_root","ptr(pointer_id,phase,root_x,root_y,time_s,hit_chain,platform_slop)"),
        2:("advance","vec![now_s.to_bits()]"),
        4:("refresh_viewports","vec![now_s.to_bits(),input_handle.is_some() as u64,input_handle.unwrap_or(0)]"),
        6:("measure_armed_row","vec![0]"),
        8:("step_scroll","vec![now_s.to_bits(),list_node,new_scroll_y.to_bits()]"),
        9:("reject_hold","vec![now_s.to_bits()]"),
        10:("cancel","vec![now_s.to_bits()]"),
        11:("key_begin","vec![now_s.to_bits(),handle_node]"),
        12:("key_step","vec![now_s.to_bits(),dir as u64]"),
        13:("key_drop","vec![now_s.to_bits()]"),
        14:("key_cancel","vec![now_s.to_bits()]"),
        15:("available_actions","vec![0,handle_node]"),
        16:("step_action","action_words(handle_node,action).to_vec()"),
        17:("sibling_offset","vec![0,row_node,engine.value(REORDER_OFFSET_NODE_BIT|row_node,Property::Translate).map_or(0,|v|v.y.to_bits())]"),
        18:("is_row_hidden","vec![0,row_node]"),
    }
    wrappers=[]
    for op,(name,arg) in commands.items():
        i=int(11<=op<=16)
        m=re.search(r"pub fn "+name+r"\((.*?)\) -> ([^{]+)\{",files[i],re.S)
        header=m[0]
        files[i]=files[i].replace(header,header.replace("fn "+name,"fn raw_"+name),1)
        params=[p.strip().split(":")[0].removeprefix("mut ") for p in m[1].split(",") if p.strip()][1:]
        if op==4:params=["measure","input_handle","now_s","engine"]
        call="self.raw_"+name+"("+",".join(params)+")"
        engine="&Engine::new()" if op in (6,15) else "_engine" if op==16 else "engine"
        prefix=f"use reorder_probe::*; if nested(){{return {call};}} let env=snapshot({engine});let mut calls=Vec::new();"
        prefix+=f"let mut args={arg};let text=vec![];" if op else "let(args,text)=packet(&lists,&handles,now_s,&env);"
        if op==4:
            call=call.replace("(measure,", "(|id|{calls.push(id);let r=measure(id);args.extend(r.as_ref().map(viewport).unwrap_or([0;9]));r},")
        if op==6:
            call=call.replace("(measure)", "(|id|{calls.push(id);let r=measure(id);args.push(r.is_some() as u64);if let Some(ref p)=r{args.extend(viewport(p)[2..6].iter().copied());}r})")
        result={1:"answer.0 as u64,&answer.1",4:"answer.is_some() as u64,answer.as_deref().unwrap_or_default()",
                6:"answer as u64,&[]",15:"0,&[]",16:"0,answer.as_slice()",17:"answer.to_bits(),&[]",18:"answer as u64,&[]"}.get(op,"0,&answer")
        action="Some(&answer)" if op==15 else "None"
        wrappers.append("/// Record an external operation.\n"+header+prefix+f"let answer={call};record(self,{op},env,{engine},args,text,calls,{result},{action});answer"+"}")
    path.write_text(files[0]+'\ninclude!("../../../reorder_probe.rs");\n')
    a11y.write_text(files[1])
    tests=root/"tests/it/gesture"
    cases=(tests/"reorder.rs").read_text().replace("mod clipping;","mod clipping{\n"+(tests/"reorder/clipping.rs").read_text()+"\n}")
    cases+="\n"+Path("oracle/reorder_edges.rs").read_text()
    recorder=Path("oracle/gesture_reorder_mod.rs").read_text()
    recorder=recorder.replace("// CASES","mod cases {\n"+cases.replace("exact_motion::","crate::")+"\n}")
    rows=Path("oracle/reorder_rows.rs").read_text()
    (root/"reorder_probe.rs").write_text(rows+"\n"+recorder+"\nimpl ReorderSession{\n"+"\n".join(wrappers)+"\n}")
    log=cargo("gesture_reorder_mod","test","--lib","-p","exact-motion","reorder_probe::","--","--nocapture","--test-threads=1")
    groups=defaultdict(list)
    for kind,owner,row in re.findall(r"(REORDER|FORK) (\d+) ([a-f0-9]+)",log):
        if kind=="FORK":
            groups[row]=groups[owner].copy()
        else:
            groups[owner].append(row)
    rows=[]
    for commands in groups.values():
        rows.append("00000000")
        rows.extend(commands)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>100,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
