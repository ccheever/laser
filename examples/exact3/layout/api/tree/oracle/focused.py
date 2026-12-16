"""Select whole K declarations transitively referenced by the named tests."""
import re

def focus(source, names):
    blocks = {}
    for part in re.split(r"(?m)(?=^(?:@export_abi|(?:pub )?(?:fn|record|sum|const)|from)\b)", source):
        m = re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)", part)
        if m:
            assert m[1] not in blocks
            blocks[m[1]] = part
    roots = {"test_la_tree_"+name for name in names}
    assert roots <= blocks.keys(), roots-blocks.keys()
    pending, used = list(roots), set()
    while pending:
        name = pending.pop()
        if name in used: continue
        used.add(name)
        pending.extend(set(re.findall(r"\b\w+\b", blocks[name])) & blocks.keys() - used)
    body = "\n".join(part for key,part in blocks.items() if key in used)
    words = set(re.findall(r"\b\w+\b",body))
    imports = []
    for prefix, symbols in re.findall("^(from .+ import )(.+)$", source, re.M):
        kept = [v for v in symbols.split(", ") if v in words or (v=="LaTreeSlot" and "la_slot_key" in words)]
        if kept: imports.append(prefix+", ".join(kept))
    return "\n".join(imports+[body])
