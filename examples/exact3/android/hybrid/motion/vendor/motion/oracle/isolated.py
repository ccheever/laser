"""Standalone mutation tests use only functions reached by that replay.

K calls here are direct. Keep every declaration and every reached function
verbatim, in join order. Compile an unmodified control for each distinct
replay and check its counts before allowing any failure to count.
"""
from pathlib import Path
import re

def suite(row):
    groups={
        "types":"path", "wasm_runtime":"velocity",
        "color_css":"color", "animation_schedule":"animation", "engine_index":"engine",
        "engine_first_frame":"engine_clock", "engine_schedule":"engine_clock",
        "engine_timeline":"engine_animate", "timeline_rows":"engine_animate", "clock_rows":"engine_clock", "engine_path":"engine_played",
        "gesture_mod":"gesture_types", "gesture_arena_step":"gesture_arena_mod",
        "gesture_reorder_a11y":"gesture_reorder_mod", "gesture_reorder_helpers":"gesture_reorder_mod",
    }
    entry,label=row[:2]
    if (entry,label) in (("gesture_arena_mod","hypot"),("gesture_arena_step","tangent")):
        return "platform"
    return groups.get(entry,entry)


def isolate(case):
    parts=[]
    functions={}
    for path in Path("join").read_text().splitlines()+["replay"]:
        if path.startswith("shared/") and "test_motion_"+Path(path).stem+"(" not in case:
            continue
        code=case if path=="replay" else Path(path).read_text()
        starts=list(re.finditer(r"^(?:@export_abi\n)?(?:pub )?(fn|const|record|sum) (\w+)",code,re.M))
        parts.append((path,None,code[:starts[0].start()]))
        for i,m in enumerate(starts):
            body=code[m.start():starts[i+1].start() if i+1<len(starts) else len(code)]
            fn=m[2] if m[1]=="fn" else None
            if fn:
                assert fn not in functions,fn
                functions[fn]=body
            parts.append((path,fn,body))
    roots=[fn for fn in functions if fn.startswith("test_")]
    assert roots
    pending=list(roots)
    seen=set()
    while pending:
        name=pending.pop()
        if name in seen:
            continue
        seen.add(name)
        for call in re.findall(r"\b(\w+)\s*\(",functions[name]):
            if call in functions:
                pending.append(call)
    selected={}
    for path,fn,body in parts:
        if fn is None or fn in seen:
            selected.setdefault(path,[]).append(body)
    return {path:"".join(lines) for path,lines in selected.items()},len(roots)


def assemble(parts,change=None):
    if change is None:
        return "\n".join(parts.values())+"\n"
    entry,label,before,after=change
    from groups import inputs
    file=str(inputs()[entry])
    text=parts[file]
    assert text.count(before)==1 and before!=after, (entry,label)
    return "\n".join(text.replace(before,after) if p==file else v for p,v in parts.items())+"\n"
