"""Exercise unchanged provider declarations with the three compiled plan loans."""
import re
from stock import *
from hashlib import sha256
import replay
import compiler_guard

literal=replay.literal


def providers():
    folder=root/"selection"
    names={}
    for path in (folder/"order").read_text().splitlines():
        text=(folder/path).read_text()
        for decl in re.finditer(r"^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*",text,re.M):
            names[decl[1]]=decl[0]
    needed=set()
    queue=["at_selection_appearance","at_selection_navigation_chrome","at_selection_hrefs",
           "at_selection_viewport","at_selection_native","cp_any_command"]
    while queue:
        name=queue.pop()
        if name in needed:continue
        needed.add(name)
        queue.extend(set(re.findall(r"\b\w+\b",names[name]))&names.keys()-needed)
    return "\n\n".join(body for name,body in names.items() if name in needed)+"\n"


def controller_tests(plan,held):
    assert not plan["derives"] and len(plan["kinds"])==len(plan["matches"])==6
    code=["pub fn test_at_navigation_main_plan() -> bool:","\tfacets fuel",
          "\tvar empty: FixedArray[u32,1]=fixed_new()"]
    for name in ["nodes","bindings","events","code","spans","text"]:
        code.append(f'\tlet {name}={literal(bytes(plan[name]))}')
    for field,call in [
        ("chrome",f'at_selection_navigation_chrome(bindings:, events:, router: {literal(plan["router"])})'),
        ("hrefs","at_selection_hrefs(bindings)"),
        ("viewport","at_selection_viewport(bindings)"),
    ]:
        code.append(f"\tif {call}!={literal(plan[field])}: return false")
    for name,want in zip(plan["kinds"],plan["matches"]):
        call=f'at_selection_native(nodes:, bindings:, derives: empty.as_slice().take(0), pool: code, spans:, text:, name: {literal(name)})'
        code.append(f"\tif {call}!={literal(want)}: return false")
    code.append("\treturn true\n")
    table,text,pool,expected=held
    columns=b"".join(i.to_bytes(4,"little") for i in table)
    code.extend(["pub fn test_at_navigation_held_plan() -> bool:","\tfacets fuel",
                 f"\tlet columns={literal(columns)}",
                 f"\tvar rows: FixedArray[u32,{len(table)}]=fixed_new()",
                 "\tfor i in 0..<rows.len: rows[i]=columns.read_u32_le(i*4)",
                 "\tvar dst: FixedArray[u64,1]=fixed_new()",
                 f"\treturn cp_any_command(p: rows.as_slice(), text: {literal(bytes(text))}, pool: {literal(bytes(pool))}, kind: 2, cursor: 0, edit dst: dst.as_mut_slice())=={literal(expected)}\n"])
    return "\n".join(code)


def main():
    pin=compiler_guard.identity()
    rows=[row for line in (here/"phase.jsonl").read_text().splitlines()
          if (row:=json.loads(line))[0]=="appearance_plan"]
    assert len(rows)==1
    _,column,expected=rows[0]
    assert column and len(column)%12==0
    code=providers()
    test=f"""pub fn test_at_navigation_scroll_plan() -> bool:
\tfacets fuel
\treturn at_selection_appearance({literal(bytes(column))})=={literal(expected)}
"""
    data={op:words for op,*words in map(json.loads,(here/"controllers.jsonl").read_text().splitlines())}
    test+=controller_tests(data["plan"][0],data["held"])
    (work/"appearance.lsrk").write_text(code+test)
    replay.native_report.run(work,replay.env,"appearance.lsrk",3)
    (work/"appearance_wasm.lsrk").write_text(code+test.replace("pub fn test_at_","@export_abi\npub fn test_at_"))
    replay.run(replay.env["LASER"],"build","appearance_wasm.lsrk","--release","--lean","--target=wasm32","-o","appearance.wasm")
    replay.run("node",root/"oracle/wasm.js","appearance.wasm","3")
    compiler_guard.verify(pin)
    result=dict(**pin,cases=3,controls=0,predicates=11,bindings=len(column)//12,
                source=sha256(code.encode()).hexdigest(),vectors=sha256(test.encode()).hexdigest())
    (work/"nav-plan-results.json").write_text(json.dumps(result,indent=2)+"\n")


if __name__=="__main__":main()
