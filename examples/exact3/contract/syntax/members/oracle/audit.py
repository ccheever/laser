"""Focus kmutate on the owning module's committed cases, without the Rust build."""
from pathlib import Path
import os, re, subprocess, sys

groups={
    "tool":"tool consequence",
    "idioms":"idiom is_method method refusal arg form",
    "params":"lookup number string",
    "test_steps":"step line named kind word",
    "anatomy":"view marks written declared empty",
    "members":"after splice names",
    "payload":"payload row constant"
}
def focused(name):
    root=Path(os.environ['CS_AUDIT'])
    source=(root/"syntax.lsrk").read_text()
    for f in Path("sources.txt").read_text().splitlines():
        source+=Path(f).read_text()+"\n"
    source+=Path("tests.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    source+=(root/"replay.lsrk").read_text()
    # Include the actual transitive K definitions for every selected test.
    expr=r"^(?:pub )?(?:fn|record|sum|const) (\w+)"
    defs=list(re.finditer(expr,source,re.M))
    sections={m[1]:source[m.start():end].replace('@export_abi\n','') for m,end in
              zip(defs,[d.start() for d in defs[1:]]+[len(source)])}
    needed=set()
    for test in sections:
        if not test.startswith("test_cs_mem_"): continue
        op=test[len("test_cs_mem_"):].split('_')
        if ('is_method' if op[0]=='is' else op[0]) not in groups[name].split(): continue
        if op[0]=="view" and op[-1]!="0": continue
        needed.add(test)
    assert needed
    pending=list(needed)
    while pending:
        text=sections[pending.pop()]
        for token in re.findall(r"\b\w+\b",text):
            if token in sections and token not in needed:
                pending.append(token)
                needed.add(token)
    Path("focused.lsrk").write_text(''.join(s for k,s in sections.items() if k in needed))
    subprocess.run([os.environ["LASER"],"test","focused.lsrk"],check=True)

if __name__=="__main__":
    focused(sys.argv[1])
