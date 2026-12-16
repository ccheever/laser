"""Fold real design text in K and compare the complete committed table."""
import json
from pathlib import Path
from handoff import counted, lit

folder = Path("shared/oracle")


def word(x):
    return x.to_bytes(4, "little")


def reply(r):
    errors = r.get("errors", [])
    body = bytearray(bytes(8) + word(0) + word(0) + word(r.get("tuples", 0)) + word(len(errors)))
    def append(record):
        body.extend(word(len(body) + 4 + len(record)) + record)
    for name, kind, i, css, variant, bits in r.get("values", []):
        append(word(kind) + word(i) + word(variant) + bits.to_bytes(8, "little") + counted(name) + counted(css))
    for name, *parts in r.get("icons", []):
        mask = sum(1 << j for j, item in enumerate(parts) if item is not None)
        append(word(9) + word(mask) + counted(name) + b"".join(counted(x or "") for x in parts))
    for line, col, code, text in errors:
        append(word(line) + word(col) + counted(code) + counted(text))
    body[4:8] = word(len(body))
    return bytes(body)


def program(rows, debug=False, selected=None):
    # The commit routine must be able to use an exact-sized output.
    out = ["", "fn forma_probe_case(text,expected: Slice[u8]) -> u32:"]
    def emit(s):
        out.append("\t" + s)
    for name, size in (("source", 8192), ("syntax", 4096), ("rows", 8192),
                       ("store", 8192), ("packet", 8192), ("filtered", 16384),
                       ("tmp", 16384), ("buf", 16384), ("icons", 4096),
                       ("vals", 8192), ("err", 4096), ("result", 8192)):
        emit(f"var {name}: Arena[u8]=arena_new(0)")
        emit(f"for j in 0..<{size}:")
        emit(f"\tif not {name}.push(0): return 1")
    for name, size in (("tab", 1024), ("digits", 256), ("graph", 512), ("work", 512)):
        emit(f"var {name}: FixedArray[u32,{size}]=fixed_new()")
    emit("var designs: Arena[FormaDesign]=arena_new(0)")
    emit("var folds: Arena[FormaFolding]=arena_new(0)")
    emit("var book=forma_design_create()")
    emit("var answers=forma_folds_create()")
    emit('let parsed=forma_design_parse(edit book:,src: text,home: b"app",source: 0,band: 0,edit lines: digits.as_mut_slice(),edit words: work.as_mut_slice(),edit tmp: tmp.as_mut_slice(),edit parsed: syntax.as_mut_slice(),edit dst: source.as_mut_slice())')
    emit('if (parsed>>32)!=0: return 2')
    emit('let end=forma_materialize(data: source.as_slice().take(book.end),chosen: work.as_slice().take(0),stem: b"",at: 4,edit dst: rows.as_mut_slice(),edit designs:)')
    emit('if end==0: return 3')
    args = ", ".join(f"edit {k}: {k}.as_mut_slice()" for k in
                     "packet filtered tab digits graph work tmp buf icons vals err result".split())
    size = "" if debug else ".take_mut(expected.len)"
    def invoke(index="0", defs='b""', vocab='b""', cap="", scratch=args):
        return ('forma_check_probe(designs:,design: ' + index +
                ',probe: 0,rows: rows.as_slice().take(end),bindings: ' + defs +
                ',vocab: ' + vocab + ',authored: false,' + scratch +
                ',edit book: answers,edit dst: store.as_mut_slice()' + cap + ',edit folds:)')
    # Exercise the public failure paths on the smallest valid design.
    # Each incomplete declaration and vocabulary loan must be rejected.
    if not debug:
        defs = word(0) + word(1) + counted("lib/view#Card")
        vocab = (word(1) + counted("ink") + word(1) + counted("#111111") + counted("#ffffff") + word(0)
                 + word(1) + counted("spacer") + word(1) + counted("large") + counted("14px")
                 + word(1) + counted("wide"))
        emit('if text.len==8:')
        emit('\tlet bindings=' + lit(defs.decode()))
        emit('\tlet vocabulary=' + lit(vocab.decode()))
        emit('\tif ' + invoke(index="designs.len") + '!=0: return 20')
        emit('\tanswers.active=4')
        emit('\tif ' + invoke() + '!=0: return 21')
        emit('\tanswers.active=0')
        emit('\tfor cut in 1..<bindings.len:')
        emit('\t\tif ' + invoke(defs="bindings.take(cut)") + '!=0: return 22')
        emit('\tfor cut in 1..<vocabulary.len:')
        emit('\t\tif ' + invoke(vocab="vocabulary.take(cut)") + '!=0: return 23')
        emit('\tfor cut in 3..<expected.len:')
        emit('\t\tif ' + invoke(cap=".take_mut(cut)") + '!=0: return 24')
        emit('\tif ' + invoke(scratch=args.replace("tab.as_mut_slice()", "tab.as_mut_slice().take_mut(0)")) + '!=0: return 25')
        emit('\tif ' + invoke(scratch=args.replace("graph.as_mut_slice()", "graph.as_mut_slice().take_mut(0)")) + '!=0: return 26')
        emit('\tif answers.end!=4 or answers.active!=0 or answers.count!=0 or folds.len!=0: return 27')
        emit('\tvar separate=forma_folds_create()')
        emit('\tvar held: Arena[FormaFolding]=arena_new(0)')
        exact = invoke(defs="bindings", vocab="vocabulary", cap=".take_mut(expected.len)")
        emit('\tif ' + exact.replace('book: answers', 'book: separate').replace('edit folds:)', 'edit folds: held)') + '!=4: return 28')
        emit('\tif separate.count!=1 or held.len!=1: return 29')
        # A single unused dial with one fixed token has a 61-word graph, including the
        # exact-sized reverse table. No edges are present.
        unused = next(text for text, _ in rows if "unused: number" in text)
        size_args = args.replace("graph.as_mut_slice()", "graph.as_mut_slice().take_mut(graph_words)")
        emit("var graph_words: u32=512")
        emit(f'if text.len=={len(unused)} and text.eq_at(0,{lit(unused)}): graph_words=61')
        for j, (name, part, limit) in enumerate([("forma t\n", "buf", 0),
                                                  ("  color.surface", "err", 0),
                                                  ("  ink = #112233\n    when state=b", "err", 0)]):
            if j==0:
                sample = name
            else:
                sample = next(text for text, _ in rows if name in text)
            cut=args.replace(f"{part}.as_mut_slice()", f"{part}.as_mut_slice().take_mut({limit})")
            emit(f'if text.len=={len(sample)} and text.eq_at(0,{lit(sample)}):')
            emit('\tif '+invoke(scratch=cut)+f'!=0 or answers.end!=4 or folds.len!=0: return {40+j}')
    emit('let h=' + invoke(cap=size,scratch=args if debug else size_args))
    emit("if h!=4: return 4")
    if not debug:
        emit('if ' + invoke() + '!=0: return 30')
    emit("if answers.active!=0 or answers.count!=1: return 5")
    emit("let bytes=store.as_slice().take(answers.end)")
    emit("for j in 4..<expected.len:")
    emit("\tif j>=bytes.len: return 6")
    emit("\tif bytes[j]!=expected[j]: return 10000+j*256+as_u32(bytes[j])")
    emit("if answers.end!=expected.len: return 7")
    emit("if expected.read_u32_le(20)!=0 and folds.len!=0: return 8")
    emit("if expected.read_u32_le(20)==0 and folds.len!=1: return 9")
    emit("return 0")
    if debug:
        out.extend(["", "pub fn main() -> u32:"])
    for j, (source, response) in enumerate(rows):
        if selected is not None and j not in selected:
            continue
        data = ''.join(f'\\x{b:02x}' for b in reply(response))
        call = f'forma_probe_case(text: {lit(source)},expected: b"{data}")'
        if debug:
            emit(f"let case{j}={call}")
            emit(f"if case{j}!=0: return {j+1}*1000000+case{j}")
        else:
            out.extend(["", "@export_abi", f"pub fn test_forma_checked_{j}() -> bool:"])
            emit("return " + call + "==0")
    if debug:
        emit("return 0")
    return "\n".join(out) + "\n"


def compare(c, stock):
    expected = json.loads((folder / "checked.json").read_text())
    for workspace in (stock, c.work / "integrated"):
        c.write(workspace / "forma/examples/checked.rs", (folder / "checked.rs").read_text())
        env = {"FORMA_ABI": str(c.abi)} if workspace.name == "integrated" else {}
        raw = c.cargo(workspace, "run", "--jobs=1", "-p", "exact-forma", "--example", "checked", env=env)
        assert json.loads(raw) == expected, "checker fixture changed"
    c.stage["checked_designs"] = len(expected)


def guards(c):
    """Both changed providers must compile and fail in the real K consumer."""
    import handoff
    import vendor
    dst = c.work / "checker-guards"
    vendor.stage(dst)
    caller = dst / "guard.lsrk"
    source, _ = handoff.program(direct=True)
    c.write(caller, source + """
pub fn main() -> u32:
	if not test_forma_lower_handoff(): return 1
	return 0
""")
    path = dst / "probe.lsrk"
    original = path.read_text()
    skip = "\tlet r=forma_probe_execute("
    wrong = "tuples: as_u32(r>>32),design:,probe:,designs:"
    assert original.count(skip) == original.count(wrong) == 1
    cases = {
        "original": original,
        "skipped": original.replace(skip, "\tif probe!=0: return book.end\n" + skip),
        "wrong_probe": original.replace(wrong, wrong.replace("probe:,", "probe: 0,")),
    }
    actual = {}
    try:
        for label, code in cases.items():
            c.write(path, code)
            actual[label] = c.run(c.laser, "run", caller, "--entry", "main", "--release").strip()
    finally:
        c.write(path, original)
    assert actual == dict(original="0", skipped="1", wrong_probe="1"), actual
    vendor.stage(dst, tests=True)
    program=failing_providers(dst,(dst / "test_probe.lsrk").read_text())
    cases=json.loads((folder / "checked.json").read_text())
    empty, = [i for i, (text, _) in enumerate(cases) if text=="forma t\n"]
    c.write(caller,program + f"\npub fn main() -> u32:\n\tif not test_forma_checked_{empty}(): return 1\n\treturn 0\n")
    actual["failure_paths"]=c.run(c.laser, "run", caller, "--entry", "main", "--release").strip()
    assert actual["failure_paths"]=="0", actual
    return actual


def failing_providers(dst, tests):
    """Inject two provider failures while keeping probe.lsrk unchanged.

    The normal tests use neither of the two reserved scratch sizes.
    A real failed push would require exhausting the allocator.
    """
    kernel = dst / "forma_probe_kernel.lsrk"
    text = kernel.read_text()
    site = "\tlet bounds=forma_preflight(s: original,edit dst:)"
    assert text.count(site)==1
    kernel.write_text(text.replace(site, "\tif g.len==13: return FORMA_PR_UNSUPPORTED\n" + site))
    writer = dst / "materialize.lsrk"
    text = writer.read_text()
    site = "\t\tif not folds.push(fold): return 0"
    assert text.count(site)==1
    writer.write_text(text.replace(site, "\t\tif dst.len==127: return 0\n" + site))
    site = "\tif text.len==8:\n"
    assert tests.count(site)==1
    call = next(line.split("let h=",1)[1] for line in tests.splitlines()
                if line.startswith("\tlet h=forma_check_probe("))
    call = call.replace(".take_mut(graph_words)", "")
    refuse = call.replace("take_mut(expected.len)", "take_mut(127)")
    unsupported = call.replace("graph.as_mut_slice()", "graph.as_mut_slice().take_mut(13)")
    assert unsupported!=call!=refuse
    guards = ("\t\tif " + refuse + "!=0: return 31\n"
              "\t\tif answers.end!=4 or answers.count!=0 or answers.active!=0 or folds.len!=0: return 32\n"
              "\t\tif " + unsupported + "!=0xffffffff: return 33\n"
              "\t\tif answers.end!=4 or answers.count!=0 or answers.active!=0 or folds.len!=0: return 34\n")
    start=tests.index("fn forma_probe_case(")
    setup=tests[start:tests.index(site)].replace("fn forma_probe_case(", "fn forma_probe_failures(")
    fixture=next(line for line in tests.splitlines() if line.startswith("\treturn forma_probe_case(text: "+lit("forma t\n")+","))
    extra=fixture.replace("return forma_probe_case(", "if forma_probe_failures(").replace("==0","!=0: return false")
    return (tests[:start] + setup + guards.replace("\t\tif ","\tif ") + "\treturn 0\n\n" +
            tests[start:].replace(fixture,extra + "\n" + fixture))


def checker_limits(dst, tests):
    """Keep the complete kernel under test, inject a rejected binding in
    the upstream registry and call two internal operations with edge inputs."""
    kernel = dst / "forma_probe_kernel.lsrk"
    text = kernel.read_text()
    gate = text.index("fn forma_accepted(")
    where = text.index("\tif errors!=0:",gate)
    text = text[:where] + "\tif tab.len==777: return false\n" + text[where:]
    # Inject upstream replies on reserved table sizes. Leave the
    # checker being mutated byte-identical to the production source.
    for name, code in [
            ("forma_begin", "\tif tab.len==779: return FORMA_SHORT\n"),
            ("forma_pr_eval",
             '\tif literal and tab.len==778: return forma_pr_success(kind:,tag: 1,body: b"\\x03\\x00\\x00\\x00\\x01\\x00\\x00\\x00x",edit dst:)\n'
             '\tif tab.len==780 and f==forma_entry(s:,field: 12,i: 0)+12: return FORMA_PR_SHORT\n')]:
        at=text.index("\n",text.index("fn " + name + "("))+1
        while text.startswith(("\tfacets ", "\trequires "),at):
            at=text.index("\n",at)+1
        text=text[:at]+code+text[at:]
    kernel.write_text(text + "\n" + (folder / "checker_limits.lsrk").read_text())
    call = next(line.split("let h=",1)[1] for line in tests.splitlines()
                if line.startswith("\tlet h=forma_check_probe("))
    short = call.replace("tab.as_mut_slice()", "tab.as_mut_slice().take_mut(777)")
    src = "forma t\ndials\n  brand: color = #123456\ntheme\n  fill = brand\n"
    sample = lit(src)
    before = (f"\tif text.len=={len(src)} and text.eq_at(0,{sample}):\n"
              f"\t\tif {short}!=0: return 51\n"
              "\t\tif " + short.replace("take_mut(777)", "take_mut(779)") + "!=0: return 53\n"
              "\t\tif not forma_probe_limits(original: packet.as_slice(),edit tab: tab.as_mut_slice(),"
              "edit g: graph.as_mut_slice(),edit vals: vals.as_mut_slice(),edit err: err.as_mut_slice(),"
              "edit tmp: tmp.as_mut_slice(),edit buf: buf.as_mut_slice()): return 52\n")
    assert short != call and sample in tests
    return ('from "forma_probe_kernel.lsrk" import forma_probe_limits\n' +
            tests.replace("\tlet h="+call,before+"\tlet h="+call))


def operand_limits(dst, tests):
    kernel=dst / "forma_probe_kernel.lsrk"
    text=kernel.read_text()
    at=text.index("\n",text.index("fn forma_scope("))+1
    while text.startswith(("\tfacets ", "\trequires "),at):
        at=text.index("\n",at)+1
    text=text[:at]+'\tif forma_equal(a: key,b: b"test.exhausted"): return FORMA_SHORT\n'+text[at:]
    kernel.write_text(text+"\n"+(folder / "operand_limits.lsrk").read_text())
    first="pub fn test_forma_lower_handoff() -> bool:\n"
    assert tests.count(first)==1
    return ('from "forma_probe_kernel.lsrk" import forma_probe_operand_limits\n' +
            tests.replace(first,first + "\tif not forma_probe_operand_limits(): return false\n"))


def packet_limits(dst, tests):
    kernel=dst / "forma_probe_kernel.lsrk"
    kernel.write_text(kernel.read_text()+"\n"+(folder / "packet_limits.lsrk").read_text())
    first="pub fn test_forma_lower_handoff() -> bool:\n"
    assert tests.count(first)==1
    return ('from "forma_probe_kernel.lsrk" import forma_probe_packet_limits\n' +
            tests.replace(first,first + "\tif not forma_probe_packet_limits(): return false\n"))
