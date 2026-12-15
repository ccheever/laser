from pathlib import Path
import re


def cases():
    lines=[]
    add=lines.append
    def load(name,field):
        words=field.split(",") if field else []
        add(f"\tvar {name}: FixedArray[u32, {max(len(words),1)}]=fixed_new()")
        for i,v in enumerate(words):
            add(f"\t{name}[{i}]={v}")
        return f"{name}.as_slice().take({len(words)})"
    def ids(field):
        return field.split(",") if field else []
    for index,row in enumerate(Path("oracle/motion.txt").read_text().splitlines()):
        raw,text,data,press,anim=row[7:].split(":")
        n=max(1,len(ids(raw))//3)
        add(f"pub fn test_ce_drawing_motion_{index}() -> bool:")
        rows=load("rows",raw)
        ends=load("ends",text)
        literal="".join("\\x"+v for v in re.findall("..",data))
        add(f'\tlet pool=b"{literal}"')
        add(f"\tvar found: FixedArray[u32,{n}]=fixed_new()")
        add(f"\tvar scratch: FixedArray[u32,{4*n}]=fixed_new()")
        args=f"rows: {rows}, ends: {ends}, pool:"
        add(f"\tif cl_press({args}, edit ids:found.as_mut_slice())!={len(ids(press))}: return false")
        for i,v in enumerate(ids(press)): add(f"\tif found[{i}]!={v}: return false")
        add(f"\tlet mask=cl_decode_layers({args}, edit scratch:scratch.as_mut_slice(), edit ids:found.as_mut_slice())")
        add(f"\tif (mask>>32)!={len(ids(anim))}: return false")
        for i,v in enumerate(ids(anim)): add(f"\tif found[{i}]!={v}: return false")
        add("\treturn true")
    return "\n".join(lines)+"\n"


def replay(work,source,run,laser):
    path=work/"motion.lsrk"
    joined=source+"\n"+cases()
    path.write_text(joined)
    output=run([laser,"test",path])
    passed=int(re.search(r"(\d+)/\d+ passed",output)[1])
    refused=[]
    for old,new in (("if id==65748: return cp_press_opacity_active(raw)","if id==65748: return true"),
                    ("if word==65647 or word==65678:","if word==65647 and word==65678:")):
        assert old in joined
        path.write_text(joined.replace(old,new))
        out=run([laser,"test",path],fail=True)
        assert "FAIL test_ce_drawing_motion" in out,out[-500:]
        refused.append(old)
    path.write_text(joined)
    return dict(passed=passed,refused=refused,command="laser test motion.lsrk")
