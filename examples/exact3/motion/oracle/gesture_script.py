from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/script.rs"
    src=path.read_text()
    wrappers=[]
    for tag,name in enumerate(["push","down_at_edge","drag","two_finger","run_arena","run_runtime"]):
        m=re.search(r"pub fn "+name+r"\((.*?)\) -> ([^{]+)\{",src,re.S)
        header=m[0]
        src=src.replace(header,header.replace("fn "+name,"fn inner_"+name),1)
        args=[p.strip().split(":")[0] for p in m[1].split(",") if p.strip()][1:]
        call="self.inner_"+name+"("+",".join(args)+")"
        if tag<4:
            fields=["","pointer_id as u64,pos[0].to_bits(),pos[1].to_bits(),time_s.to_bits(),edge.leading.to_bits(),edge.trailing.to_bits()",
                "pointer_id as u64,from[0].to_bits(),from[1].to_bits(),to[0].to_bits(),to[1].to_bits(),t0.to_bits(),t1.to_bits(),steps as u64,release as u64",
                "p0 as u64,p1 as u64,center[0].to_bits(),center[1].to_bits(),r0.to_bits(),r1.to_bits(),a0.to_bits(),a1.to_bits(),t0.to_bits(),t1.to_bits(),steps as u64,release as u64"][tag]
            before=f"let start=self.actions.len();let mut arg:Vec<u64>=vec![{fields}];"
            before+= "script_probe::encode(&action,&mut arg);" if not tag else "arg.extend(hit_chain);"
            after=f"script_probe::emit({tag},&arg,&answer.actions[start..]);"
        else:
            before="script_probe::start();"
            after=f"script_probe::finish({tag},answer.is_err(),&self.actions);"
        wrappers.append("/// Capture script inputs and output.\n"+header+before+"let answer="+call+";"+after+"answer}")
    for tag,name in enumerate(["step_down","step","advance","detach_node","set_node_enabled","interrupt_all","cancel_node","arena_mut().set_node_enabled","arena_mut().interrupt_all"],1):
        for obj in ("arena","runtime"):
            if obj=="runtime" and tag in (5,6):continue
            target=("let _ = " if tag>=8 else "out.extend(")+obj+"."+name+"("
            src=src.replace(target,f"script_probe::dispatch({tag});"+target)
    path.write_text(src+'\ninclude!("../../script_probe.rs");\n')
    tests=root/"tests/it/gesture"
    cases=(tests/"mod.rs").read_text().split("mod commit;")[0]
    for tag in ("program","dsl"):
        cases+="\nmod "+tag+" {\n"+(tests/(tag+".rs")).read_text()+"\n}\n"
    recorder=Path("oracle/gesture_script.rs").read_text()
    recorder=recorder.replace("// CASES","mod cases {\n"+cases.replace("exact_motion::","crate::")+"\n}")
    (root/"script_probe.rs").write_text(recorder+"\nimpl GestureScript{\n"+"\n".join(wrappers)+"\n}")
    log=cargo("gesture_script","test","--lib","-p","exact-motion","script_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"SCRIPT ([a-f0-9]+)",log)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>250,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"
