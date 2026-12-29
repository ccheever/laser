"""Two different questions about a program. What did we admit, and which calls can we see?"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from generic import said
from leads import ASKS, BROUGHT, STOPS, THREAD, Blind, Leads, soon
from syntax import nodes


# @ref LLP 0068.022.001#revised-trial — examine the input of this build, including unused declarations.
def boundaries(g):
    for d in g.fns("extern"):
        yield d[1], f"extern {d[2]}"
    for d in g.raw.values():
        yield d[1], f"raw {d[2]}"
    for n in g.devices:
        yield g.decls[n][1], f"raw record {n}"
    for blocks in g.asm.values():
        for d in blocks:
            yield d[1], f"handwritten instructions for {d[2]}"
    for root in (list(g.decls.values()), list(g.fast.values()), list(g.turned.values())):
        for e in nodes(root):
            if e[0] == "call" and e[2][0] == "name" and e[2][2] in ("secret", "unique"):
                yield e[1], f"{e[2][2]}() uses system randomness"


def uses_entropy(g):
    return "secret_u64" in g.helpers or "unique_" in g.helpers


def limited_names(tool, g, entries):
    public = {d[2]: g.cname(d) for d in g.fns("pub")}
    for entry in entries:
        if entry not in public:
            raise tool.Mistakes(f"--no-extern: no public function {entry}")
        yield public[entry]


def restricted(tool, a):
    """Check the same S translation unit we emit. Only the mixed program may link companions."""
    if (a.js or a.wasm or a.parts or a.flags or a.cores or a.notes or a.tried or a.target or a.believe_same
            or a.before or a.at != 0x40080000 or not a.o or a.o.suffix not in (".c", ".o", ".so", ".dylib")):
        raise tool.Mistakes("builder limits support one native build with default settings, -o FILE.c, .o, .so or .dylib")
    g = tool.program(a.file)
    out, lies = a.o.absolute(), (tool.WHERE[0] or a.o).absolute()      # it is made in one place and moved to another
    if lies.is_symlink():
        raise tool.Mistakes("builder limits require a regular output path")
    companions = []
    for path, _ in sorted(g.loaded):
        c = path.with_suffix(".c")
        if c.is_file():
            if c.resolve() == lies.resolve():
                with c.open("rb") as source:
                    if source.read(len(tool.STYLE.encode())) != tool.STYLE.encode():
                        raise tool.Mistakes(f"will not overwrite native companion {c}")
            else:
                companions.append(c)
    if a.allow:
        bad = [f"{g.where(at)}: {what}" for at, what in sorted(set(boundaries(g)))]
        for path, _ in sorted(g.loaded):
            if path.suffix != ".lsrr":
                bad.append(f"{path.name}: only .lsrr files")
        bad.extend(f"native companion {c.name}" for c in companions)
        if bad:
            raise tool.Mistakes("--allow none excludes\n" + "\n".join(bad))
    elif g.raw or g.asm:
        raise tool.Mistakes("--no-extern: use a native S program without handwritten assembly")
    tool.ready(a.file, checked=g)
    text = tool.library(g)
    tool.check(g)
    # Also check generated helpers after specialization, independently of the source scan.
    if a.allow and uses_entropy(g):
        raise tool.Mistakes("--allow none excludes an implicit request for system randomness")
    entries = tuple(limited_names(tool, g, a.no_extern or ()))
    tool.unproved(g, a.file)
    with tempfile.TemporaryDirectory(dir=out.parent) as folder:
        c = Path(folder, "unit.c")
        target = Path(folder, "result" + out.suffix)
        if target.suffix == ".c":
            target.write_text(tool.STYLE + text)
        else:
            c.write_text(text)
            mode = ["-c"] if out.suffix == ".o" else tool.shared(out)
            extra = tool.objects(a.file) if a.no_extern and out.suffix != ".o" else ()
            tool.compile_([*tool.SHIPPED, *tool.apart(text), *mode, "-fPIC", "-fvisibility=default", "-o", target, c, *extra])
        if entries:
            soon(tool, g, text, no_extern=entries)
        tool.promised(g, text, target)
        target.replace(out)
    return 0


# @ref LLP 0068.022.000#revised-trial — the edges are from the pre-optimization IR. Never cross an opaque call.
def endpoint(graph, key):
    file, symbol = key
    name = symbol.lstrip(":")
    if file is None:
        if name in graph.externs:
            return "extern " + said(graph.externs[name])
        if name in graph.g.raw:
            return "raw " + said(name)
    if symbol in STOPS:
        return "failed check"
    if key in graph.calls:
        return None
    if symbol == "?":
        return "unknown indirect call"
    if symbol == THREAD:
        return "thread-local storage"
    if name in ASKS:
        return "allocation " + name
    if name == "free":
        return "release free"
    if name in ("arc4random_buf", "getentropy"):
        return "system randomness " + name
    if name.startswith("llvm."):
        if name.startswith(("llvm.memcpy.", "llvm.memset.", "llvm.memmove.")):
            return "intrinsic " + name.split(".")[1]
        return ""
    if BROUGHT.fullmatch(name):
        return "runtime " + name
    return "unknown call " + name


def paths(graph, start, names, devices):
    """One shortest witness for each distinct boundary. A cycle need only be visited once."""
    todo, parent, found = [start], {start: None}, {}

    def record(key, label):
        if not label or label in found:
            return
        path = []
        while key is not None:
            if key in names:
                path.append(names[key])
            key = parent[key]
        found[label] = " -> ".join(reversed(path))

    for here in todo:
        for device in devices.get(here, ()):
            record(here, "device model " + device)
        label = endpoint(graph, here)
        if label is not None:
            record(parent[here] if here != start and label.startswith("raw ") else here, label)
            continue
        for edge, _ in graph.calls[here]:
            # Raw bodies are trusted as a whole. Do not substitute the call graph of the plain model.
            word = edge.lstrip("&")
            to = (None, word) if word.startswith(":") and word[1:] in graph.g.raw else graph.whom(graph.at.get(here), edge)
            if to is not None and to not in parent:
                parent[to] = here
                todo.append(to)
    return found


def imports(tool, text, graph):
    """Reconcile the inspection unit with its optimized object. No attribution of new calls to a root."""
    with tempfile.TemporaryDirectory() as folder:
        source, obj = Path(folder, "inspect.c"), Path(folder, "inspect.o")
        source.write_text(text)
        tool.compile_([*tool.SHIPPED, *tool.apart(text), "-fPIC", "-c", "-o", obj, source])
        done = subprocess.run(["nm", "-u", obj], capture_output=True, text=True)
        if done.returncode:
            raise tool.Mistakes("effects: could not read native object imports")
    symbols = {line.split()[-1] for line in done.stdout.splitlines() if line.strip()}
    if sys.platform == "darwin":
        symbols = {n.removeprefix("_") for n in symbols}
    known = {edge.lstrip("&")[1:] for edges in graph.calls.values() for edge, _ in edges if edge.lstrip("&").startswith(":")}
    print("Native inspection object (all functions), undefined symbols: " + (", ".join(sorted(symbols)) or "none"))
    if symbols - known:
        print("  absent from the lowered call graph: " + ", ".join(sorted(symbols - known)))


def report(tool, path, only):
    g = tool.ready(path)
    g.real = True
    text = tool.library(g, start=g.fns("fn", "pub"), marks=True)
    tool.check(g)
    functions = g.fns("fn", "pub")
    # Retain otherwise unused private functions in this inspection alone.
    text = re.sub(r"^static (?=[^;\n{}]*\bf_\w+\([^;\n{}]*\) \{)", "static __attribute__((used)) ", text, flags=re.M)
    graph = Leads(g, text, tool.CLANG[1:])
    try:
        graph.load(0)
    except Blind:
        raise tool.Mistakes("effects: could not read the lowered calls") from None
    names, devices, rows = {}, {}, []
    for d in functions:
        n = d[2]
        key = (None, ":" + n) if n in g.raw else graph.start(g.cname(d))
        names[key] = said(n)
        devices[key] = sorted({e[2] for e in nodes(d[5]) if e[0] == "make" and e[2] in g.devices})
        rows.append((d, key))
    if only:
        copies = g.all_copies()

        def matches(w, d, key):
            called = g.plan.all_called(w)
            return names[key] == w or d[2] in called or copies.get(d[2], (None,))[0] in called

        selected = set()
        for w in only:
            found = {k for d, k in rows if matches(w, d, k)}
            if not found:
                raise tool.Mistakes(f"effects: no concrete function {w}")
            selected.update(found)
        rows = [(d, k) for d, k in rows if k in selected]
    print("Lowered S bodies before optimization. Public argument checks excluded. Ends at failed checks. Raw and extern may do anything.")
    for d, key in rows:
        print(f"{names[key]} ({g.where(d[1])})")
        found = paths(graph, key, names, devices)
        if not found:
            print("  no boundary seen")
        for label, steps in sorted(found.items()):
            print(f"  {steps} -> {label}")
    if g.raw or g.asm:
        print("Handwritten instructions: no host object comparison")
    else:
        imports(tool, text, graph)
    return 0
