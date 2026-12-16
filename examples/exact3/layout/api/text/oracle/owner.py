"""Use the same algorithms with a retained K arena as the backing store.

Arena[u32] has no as_mut_slice. The owned entry lends whole arenas to
the index, interner and hash functions. The external offer stays a Slice.
No bodies are transcribed from the Rust checkout.
"""
from pathlib import Path


def source():
    fields = [Path("..", p) for p in ("shared.lsrk", "core/budget.lsrk",
                                     "core/pages.lsrk", "core/lib.lsrk")]
    fields += [Path(p) for p in ("vendor/base/text.lsrk", "paragraph.lsrk", "shaper.lsrk")]
    parts = [p.read_text() for p in fields]

    def owned(src):
        return src.replace("store: Slice[u32]", "store: Arena[u32]").replace(
            "tree: Slice[u32]", "tree: Arena[u32]")

    parts.append(owned(Path("index.lsrk").read_text()))
    parts.append(Path("lines.lsrk").read_text().replace("data: Slice[u32]", "data: Arena[u32]"))
    parts.append(owned(Path("intern.lsrk").read_text()))
    parts.append(owned(Path("../shared/line_holds.lsrk").read_text()))
    parts.append(Path("../shared/inline_cache.lsrk").read_text())
    shape = Path("oracle/shape_abi.lsrk").read_text()
    parts.append(shape[:shape.index("fn la_text_input")])
    lines = Path("oracle/line_abi.lsrk").read_text()
    parts.append(lines[:lines.index("@export_abi")])
    parts.append(owned(lines[lines.index("fn la_text_lookup"):lines.index("fn la_text_line_glyph")]))
    parts.append(lines[lines.index("fn la_text_visit("):])
    parts.append(Path("oracle/owner.lsrk").read_text())
    # The ordinary exports live in the main archive.
    return "\n".join(parts).replace("@export_abi\n", "").replace("pub fn ", "fn ")


def build():
    from gate import OUT, LASER, run
    from hashlib import sha256
    from imports import consumer, modules
    schema = Path("../shared.lsrk").read_text()
    private,fields,_ = modules(schema)
    code = source()
    assert code.startswith(schema)
    assert (OUT/"exchange.lsrk").read_text()==fields
    code = consumer(private+code[len(schema):],fields,module="exchange.lsrk")
    path = OUT/"owned.lsrk"
    path.write_text(code)
    run(LASER, "build", path, "--owner", "LaTextStorage", "--release", "--lean",
        "--emit-abi", OUT, "--static-lib", OUT/"libowned.a")
    return sha256(code.encode()).hexdigest()


def tests():
    code = source()
    cases = Path("oracle/owner_tests.lsrk").read_text()
    # Exercise refusal without exhausting the host allocator. The copy
    # changes only the store's initial allocation budget.
    limited = code[code.index("owner LaTextStorage:"):].replace(
        "LaTextStorage", "LaTextLimited").replace("store: Arena[u32]=arena_new(0)",
                                                  "store: Arena[u32]=arena_new(1)")
    return code+cases+"\n"+limited+"""
pub fn test_la_text_owned_exhaustion() -> bool:
	var a: LaTextLimited=LaTextLimited()
	var data: FixedArray[u32, 19]=fixed_new()
	var s: FixedArray[u32, 22]=fixed_new()
	let accepted=a.offer(data: data.as_slice(), count: 1, hash: 0, supplied: false, edit s: s.as_mut_slice())
	return not accepted
"""


def witnesses():
    """Copy just the tested owner and change one expression per copy."""
    from gate import OUT, LASER, run
    import json
    import re
    code = tests()
    changes = [
        (18, "true", "false", "reuse"),
        (18, "la_text_offer(edit store:, data:, n: count, hash:, supplied:, edit s:)", "false", "reuse"),
        (19, "not la_line_valid(data:, count:)", "false", "limits"),
        (23, "header==0", "false", "limits"),
        (25, "false", "true", "limits"),
        (100, "pending!=0", "true", "finish"),
        (26, "<", "<=", "reuse"),
        (27, "false", "true", "exhaustion"),
        (36, "goal==0", "false", "limits"),
        (37, "<", "<=", "reuse"),
        (40, "status==1", "true", "current"),
        (47, "not la_line_hold_current(hold:, arena: identity, tree:, store:)", "false", "current"),
        (52, "op==2", "false", "current"),
        (54, "leaf==0", "false", "missing"),
        (78, "start>", "start>=", "limits"),
        (78, "dst.len>", "dst.len>=", "paragraph"),
    ]
    names = []
    copies = []
    lines = Path("oracle/owner.lsrk").read_text().splitlines()
    for i, (n, before, after, suffix) in enumerate(changes):
        name = "test_la_text_owned_"+suffix
        names.append(name)
        kind = "LaTextLimited" if suffix=="exhaustion" else "LaTextStorage"
        owner = code.split("owner "+kind+":", 1)[1].split("pub fn test_", 1)[0]
        body = re.search(r"pub fn "+name+r"\(.*(?:\n\t.*)*", code)[0]
        old = lines[n-1]
        assert owner.count(old)==old.count(before)==1
        trial = "owner "+kind+":"+owner.replace(old,old.replace(before,after))+"\n"+body
        copies.append(trial.replace(kind, "LaTextTrial"+str(i)).replace(name, "test_fault_"+str(i)))
    path = OUT/"owner_faults.lsrk"
    module = path.with_suffix(".wasm")
    path.write_text((code+"\n"+"\n".join(copies)+"\n").replace(
        "pub fn test_", "@export_abi\npub fn test_"))
    run(LASER, "build", path, "--target=wasm32", "--dev", "--force-all-checks",
        "--wasm-ld-arg", "-z", "--wasm-ld-arg", "stack-size=1048576", "-o", module)
    survived = json.loads(run("node", "oracle/witness.mjs", module, *names))
    assert not survived, [changes[i] for i in survived]
    print("Owner witnesses rejected", len(changes), "mutations")
    return len(changes)
