"""Build independent directed faults together, sharing unmodified callees.

Each fault changes exactly one substring. Clone its declaration and
all callers under a unique prefix. No fault can call another variant.
Run each export set in a fresh Wasm instance against the same vectors.
"""
import hashlib
import re

DECL = re.compile(r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const) (\w+)\b.*\n(?:\n*[ \t].*\n)*")
TOKEN = re.compile(r'b?"(?:\\.|[^"\\])*"|//[^\n]*|\b\w+\b')


def variants(code, table):
    units = list(DECL.finditer(code))
    declarations = {u[1]: u for u in units}
    assert len(declarations) == len(units)
    callers = {name: set() for name in declarations}
    for unit in units:
        for key in set(TOKEN.findall(unit[0])) & declarations.keys():
            callers[key].add(unit[1])
    labels = set()
    for index, line in enumerate(table.splitlines()):
        label, old, new = line.split("\t")
        old, new = (s.replace("\\n", "\n").replace("\\t", "\t") for s in (old, new))
        assert label not in labels and old != new and code.count(old) == 1, label
        labels.add(label)
        at = code.index(old)
        [changed] = [u for u in units if u.start() <= at and at+len(old) <= u.end()]
        assert old in changed[0]
        names = {changed[1]}
        pending = [changed[1]]
        while pending:
            for name in callers[pending.pop()] - names:
                names.add(name)
                pending.append(name)
        prefix = f"fault{index}_"
        aliases = {n: (prefix.upper() if n.isupper() else prefix) + n for n in names}
        assert not declarations.keys() & set(aliases.values())
        exports = []
        parts = []
        for unit in units:
            if unit[1] not in names:
                continue
            body = unit[0]
            if unit[1] == changed[1]:
                body = body.replace(old, new)
            if body.startswith("@export_abi\n"):
                exports.append(unit[1])
            clone = TOKEN.sub(lambda m: aliases.get(m[0], m[0]), body)
            assert not names.intersection(TOKEN.findall(clone))
            parts.append(clone)
        assert exports, label
        yield label, prefix, exports, "\n".join(parts)


def check(ctx, code, oracle, report, table=None):
    if table is None:
        table = (oracle / "mutations.tsv").read_text()
    rows = list(variants(code, table))
    assert rows
    report["faults"] = {}
    for i in range(0, len(rows), 12):
        chunk = rows[i:i+12]
        path = ctx.work / f"faults{i}.lsrk"
        path.write_text(code + "\n" + "\n".join(r[3] for r in chunk))
        wasm = path.with_suffix(".wasm")
        ctx.run(ctx.laser, "build", path, "--release", "--lean", "--target=wasm32", "-o", wasm)
        # Establish an unchanged control in the very same binary.
        args = ("node", ctx.root/"oracle/direct.js", wasm, "components", oracle/"vectors.tsv")
        ctx.run(*args)
        for label, prefix, exports, source in chunk:
            failed = ctx.run(*args, prefix, *exports, reject=True)
            assert "AssertionError" in failed and " vector " in failed, (label, failed[:250])
            report["faults"][label] = {"exports": exports, "sha256": hashlib.sha256(source.encode()).hexdigest()}
            report["rejected"].append(label)
            print("rejected", label)
