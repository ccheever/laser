from pathlib import Path as P
import json, re, hashlib, shutil
from sheet import lit


def function(s,name,indent=""):
    i=s.index("fn "+name+"(")
    return s[i:s.index("\n"+indent+"}",i)+len(indent)+2]


def harvest(root,work,run,vectors):
    motion = (root/"web/src/motion.rs").read_text()
    events = json.loads((root/"plan/tables/format.json").read_text())["enums"]["EventKind"]
    props = json.loads((root/"kernel/tables/schema.json").read_text())["props"]
    rows = [json.loads(x) for x in P("../styles/oracle/table.jsonl").read_text().splitlines()]
    enum = ",".join(f"{s.capitalize()}={i}" for i,s in enumerate(events))
    variants = ",".join("EventKind::"+s.capitalize() for s in events)
    styles = ",".join(f"{s}={i}" for i,s,*_ in rows)
    style_lookup = ",".join(f"{i}=>Some(Self::{s})" for i,s,*_ in rows)
    prop = ",".join(name+"="+str(next(p["id"] for p in props if p["name"]==name[0].lower()+name[1:])) for name in ["Dataset","ReorderFor","ReorderGroup"])
    definitions=f"""
#![allow(dead_code)]
extern crate self as exact_plan;
extern crate self as exact_kernel_style;
#[derive(Copy,Clone,PartialEq)]
enum EventKind {{{enum}}}
const EVENTS:&[EventKind]=&[{variants}];
enum PropId {{{prop}}}
enum StyleId {{{styles}}}
impl StyleId {{fn from_bit(x:u32)->Option<Self>{{match x {{{style_lookup},_=>None}}}}}}
"""
    funcs = [function(motion,n) for n in ["is_motion_event","runtime","dynamic_style"]]
    funcs.append(function((root/"web/src/routes.rs").read_text(),"select_template"))
    funcs.append("impl Motion {"+function(motion,"detect","    ")+"}")
    funcs.extend(re.findall(r"^pub\(crate\) const .*;$",motion,re.M))
    src=definitions+P("oracle/motion.rs").read_text()+"\n"+"\n".join(funcs)
    (work/"motion.rs").write_text(src)
    shutil.copyfile(root/"web/src/motion-runtime.js",work/"motion-runtime.js")
    run("rustc","-O","--edition=2021","motion.rs","-o","motion",cwd=work)
    vectors("motion",run(work/"motion"))


def tests(lines):
    cases=[]
    for row in P("oracle/motion.txt").read_text().splitlines():
        op,a,b,c = row.split(" ")
        if op=="detect":
            cases.append(f'web_css_test_detect(event: {a}, binding: {b}, expect: {c})')
        elif op=="event":
            cases.append(f'(web_css_motion_event({a})=={c})')
        elif op=="style":
            cases.append(f'web_css_test_style(id: {a}, kind: {b}, want: {lit(c)})')
        else:
            if b=="4" and c:
                digest=lit(hashlib.sha256(b"abc").hexdigest())
                lines.append(f"pub fn test_web_css_assets_{a}() -> bool:\n\tfacets fuel\n\treturn web_css_test_assets(flags: {a}, js: {lit(c)}, digest: {digest})")
            cases.append(f'web_css_test_emit(flags: {a}, part: {b}, want: {lit(c)})')
    for data in [b"",b"abc",bytes(range(256))]:
        cases.append(f'web_css_test_digest(data: {lit(data.hex())}, want: {lit(hashlib.sha256(data).hexdigest())})')
    for i in range(0,len(cases),12):
        body="\n".join("\tif not "+case+": return false" for case in cases[i:i+12])
        lines.append(f"pub fn test_web_css_motion_{i}() -> bool:\n\tfacets fuel\n{body}\n\treturn true")
