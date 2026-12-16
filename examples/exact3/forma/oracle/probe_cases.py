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
    emit('let h=' + invoke(cap=size))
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
