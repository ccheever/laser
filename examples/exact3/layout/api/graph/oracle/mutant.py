"""Run the graph tests affected by a change in a kmutate copy."""
import os, re, subprocess, tempfile
from pathlib import Path
from join import abi_source, names
from replay import tests


# Enumerate complete function dependency closures, retaining all declarations.
def closure(code, roots):
    pattern=r"(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*"
    bodies={m[1]:m[0] for m in re.finditer(pattern,code)}
    seen=set()
    todo=roots.copy()
    while todo:
        n=todo.pop()
        if n in seen: continue
        seen.add(n)
        todo.extend(k for k in re.findall(r"\b(\w+)\(",bodies[n]) if k in bodies)
    return re.sub(pattern,lambda m:m[0] if m[1] in seen else "",code)

def replay():
    generated, roots, _ = tests(Path("oracle/vectors.txt").read_text(),Path("oracle/cases.txt").read_text())
    code=abi_source+"\n"+generated
    # Compile only reachable K. The unmodified replay includes every group
    # and vector. Omit uncalled functions, never an assertion.
    focus=os.environ.get("GRAPH_FOCUS")
    if focus:
        groups={
            "growth":"growth",
            "links":"records_links",
            "lifetime":"[0-9]+|payload_leaf|capacity|saturation|growth|resume|chunk|reentrant",
            "values":"overflow.*|normalize.*|memo.*|child|values.*",
            "payload":"child|capacity|payload.*|[0-9]+",
            "services":"producer|holds|normalization|services.*|[0-9]+",
            "records":"columns|column_order|child|flag.*|records.*",
            "cache":"cache.*|basis.*|sizes.*|atomic|[0-9]+",
            "drain":"[0-9]+|capacity|saturation|resume|chunk|reentrant|drain.*|child",
        }
        roots=[n for n in roots if re.fullmatch("test_la_graph_("+groups[focus]+")",n)]
        assert roots
    small=closure(code,roots)
    names_text=re.findall(r"^pub fn (test_la_\w+)\(",small,re.M)
    assert names_text==roots
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as td:
        src=Path(td)/"graph_tests.lsrk"
        src.write_text(small)
        names([src])
        subprocess.run([os.environ["LASER"],"test",src,"--json"], check=True)

if __name__=="__main__":
    from host import native_linker
    native_linker()
    if os.environ.get("GRAPH_FOCUS")=="lifetime":
        # Bad allocation can create a cycle before later tests get to run.
        os.environ["GRAPH_FOCUS"]="growth"
        replay()
        os.environ["GRAPH_FOCUS"]="lifetime"
    replay()
