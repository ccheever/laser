"""Specialize the backing stores for freestanding K. Keep the native traversal."""
from pathlib import Path
import re


def fixed(library):
    start = library.index("fn lb_band_reserve(")
    end = library.index("fn lb_band_insert(")
    s = library[end:]
    s = s.replace("Arena[LbBandRect]", "Slice[u64]").replace("Arena[LbBandNode]", "Slice[u64]")
    s = re.sub(r'nodes\.at\((.+?)\)', r'lb_fixed_load(nodes:,index: \1)', s)
    s = re.sub(r'small\.at\((.+?)\)', r'lb_fixed_read(small:,index: \1)', s)
    s, n = re.subn(r'nodes\[(n.lo|n.hi|index)\]=(.+)', r'let stored=lb_fixed_store(edit nodes:,index: \1,n: \2)', s)
    assert n == 3
    s = s.replace("small.push(rect)", "lb_fixed_push(edit small:,rect:)")
    s = re.sub(r'^(\s*)for i in 0\.\.<small.len:', r'\1let nsmall=as_u32(small[0])\n\1for i in 0..<nsmall:', s, flags=re.M)
    s = s.replace("small.len", "as_u32(small[0])").replace("small.clear()", "small[0]=0")
    # Failed promotion leaves no live rows, root reinitialized at the next reserve.
    s = s.replace("nodes.clear()", "// Unpublished nodes")
    s, owner = s.split("owner LbBands:")
    replay = Path("oracle/replay.lsrk").read_text().replace(
        "var bands: LbBands=LbBands()", "small[0]=0\n\tvar state=LbBandState(used: 0)")
    replay = replay.replace("bands.promoted()", "(state.used!=0)")
    # Lend the storage the owner would have passed to each method.
    for method in owner.split("\n\tfn ")[1:]:
        name, body = method.split("(", 1)
        if name == "promoted":
            continue
        edit = "edit " if name == "add" else ""
        decl = f"{edit}small: Slice[u64], {edit}nodes: Slice[u64], {edit}state: LbBandState, "
        call = f"{edit}small:, {edit}nodes:, {edit}state:, "
        s += f"\nfn lb_fixed_{name}(" + decl + body.replace("\n\t", "\n")
        replay = replay.replace("bands." + name + "(", f"lb_fixed_{name}(" + call)
    replay = replay.replace("fn lb_replay(", "fn lb_replay(edit small: Slice[u64],edit nodes: Slice[u64],")
    replay = replay.replace("lb_replay(rows:)", "lb_replay(edit small:,edit nodes:,rows:)")
    replay = replay.replace("fn lb_batch(", "@export_abi\nfn lb_batch(edit small: Slice[u64],edit nodes: Slice[u64],")
    return library[:start] + Path("bands/wasm.lsrk").read_text() + s + "\n" + replay
