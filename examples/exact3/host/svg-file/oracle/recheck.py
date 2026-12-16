"""Re-run a file's vector families and their transitive K dependencies."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from parts import joined, make_cases

# Group selection is fixed across all copies, including the control.
groups = {
    "lib": "vector",
    "text": "vector xml font byte_edges",
    "xml": "xml budget",
    "pages": "page",
    "natural": "size audit",
    "css": "css work sheet",
    "types": "tree budget xml",
    "schema": "prop row",
    "attribute": "prop row patch font_index",
    "lower": "tree island",
    "cascade": "merge css",
    "values": "value font audit",
    "diagnostics": "msg patch row",
}


def select(source, group):
    starts = list(re.finditer(
        r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) +(\w+)", source))
    bodies = {}
    for i, match in enumerate(starts):
        end = starts[i+1].start() if i+1 < len(starts) else len(source)
        assert match[1] not in bodies
        bodies[match[1]] = source[match.start():end]
    roots = tuple("test_svg_"+prefix for prefix in groups[group].split())
    used = {name for name in bodies if name.startswith(roots)}
    assert used and all(any(k.startswith(r) for k in used) for r in roots)
    todo = list(used)
    while todo:
        body = bodies[todo.pop()]
        deps = set(re.findall(r"\b\w+\b", body)).intersection(bodies) - used
        used.update(deps)
        todo.extend(deps)
    return "\n".join(body for name, body in bodies.items() if name in used)


if __name__ == "__main__":
    code = joined()+make_cases()[1]
    if len(sys.argv)>1:
        code = select(code, sys.argv[1])
    with tempfile.TemporaryDirectory() as d:
        path = Path(d)/"cases.lsrk"
        if len(sys.argv)>1:
            # One entry per copy. A nonzero ordinal identifies the first
            # failing test. The complete check separately uses laser test.
            tests = re.findall(r"(?m)^pub fn (test_\w+)\(", code)
            assert tests
            # A broken cursor must fail its single-step assertion before
            # any parser loop can stall on the same input.
            first = {"xml":"xml_progress", "text":"byte_edges", "lower":"tree_edges"}
            if sys.argv[1] in first:
                name="test_svg_"+first[sys.argv[1]]
                tests.remove(name)
                tests.insert(0,name)
            code += "\n@export_abi\npub fn cases() -> u32:\n\tfacets no_gc, fuel\n"
            for index, name in enumerate(tests, 1):
                code += f"\tif not {name}(): return {index}\n"
            path.write_text(code+"\treturn 0\n")
            result = subprocess.check_output(
                [os.environ["LASER"],"run",path,"--entry","cases"], text=True
            )
            if result.strip()!="0":
                raise SystemExit("Failed replay at ordinal "+result)
        else:
            path.write_text(code)
            subprocess.run([os.environ["LASER"],"test",path],check=True)
