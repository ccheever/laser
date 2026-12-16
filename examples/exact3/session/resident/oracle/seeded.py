"""Compile one native and wasm batch of independent faults for the Cargo harness."""
from pathlib import Path
import re

# Copy the changed definition and just the callers on the way to its
# selected vector. Unchanged helpers, types and providers stay shared.
def definitions(text):
    defs = {}
    for block in re.split(r"(?m)(?=^(?:@|(?:pub )?(?:fn|owner|record|sum|const) ))", text):
        m = re.match(r"(?:pub )?(?:fn|owner) (\w+)", block)
        if m:
            assert m[1] not in defs
            defs[m[1]] = block.strip()+"\n"
    return defs


def fault_graph(source, tests):
    seeds = Path("oracle/seeds.tsv").read_text().splitlines()
    cases = Path("oracle/seed-cases.txt").read_text().splitlines()
    assert len(seeds) == len(cases) > 0
    old = 'if claim.session!=held.session: return 5\n\tif claim.owner!=held.owner: return 8'
    new = '\n\t'.join(reversed(old.split('\n\t')))
    pairs = [row.split('\t') for row in seeds] + [(old, new)]
    cases.append('test_ses_resident_auth_98')
    blocks = definitions(source+tests)
    words = {f:set(re.findall(r"\b\w+\b", body)) & blocks.keys() for f, body in blocks.items()}
    code = [source, tests]
    exports = []
    for i, ((a,b),case) in enumerate(zip(pairs,cases),1):
        assert a in source and case in blocks, (i, a, case)
        changed = definitions(source.replace(a,b,1)+tests)
        diff = {f for f in blocks if changed[f]!=blocks[f]}
        assert len(diff)==1, (i,diff)
        needed = {case}
        while True:
            size = len(needed)
            for f in list(needed):
                needed.update(words[f])
            if size == len(needed): break
        while True:
            more = {f for f in needed if words[f] & diff} - diff
            if not more: break
            diff.update(more)
        assert case in diff, (i, a, case)
        rename = {f: f+"_fault"+str(i) for f in diff}
        for f in blocks:
            if f in diff:
                code.append(re.sub(r"\b\w+\b",lambda m:rename.get(m[0],m[0]),changed[f]))
        for name,fn in [('clean',case),('fault',rename[case])]:
            exports.append(f"@export_abi\npub fn ses_audit_{name}_{i}() -> bool:\n\treturn {fn}()\n")
    graph = "\n".join(code).replace("@export_abi\n","").replace("pub fn ","fn ")
    return graph+"\n"+"\n".join(exports), cases


def compile_cases(source, tests, dest, laser, run):
    graph, cases = fault_graph(source, tests)
    (dest/"controls.lsrk").write_text(graph)
    run(laser,"build","controls.lsrk","--lean","--release","--target=wasm32","-o","controls.wasm")
    p = run("node",Path("oracle/controls.js").resolve(),"controls.wasm",str(len(cases)),timeout=30)
    assert int(p.stdout)==len(cases)
    run(laser,"build","controls.lsrk","--lean","--release","--emit-abi",".","--static-lib","libcontrols.a")
    return cases
