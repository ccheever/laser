"""Rebuild every consumer of a mutated declaration, then run all vectors.

The fixed archive is compiled once per file. It cannot reference a
changed declaration. Shared callees are private copies in the other unit.
"""
from pathlib import Path
import re

DECL = re.compile(r"^(?:@export_abi\n)?(?:pub )?(?:record|const|sum|fn) (\w+)\b", re.M)


def transitive(seed, edges):
    used = set(seed)
    pending = list(seed)
    while pending:
        for entry in edges[pending.pop()] - used:
            used.add(entry)
            pending.append(entry)
    return used


def split(program, path):
    """Return standalone K units with disjoint sets of exported names."""
    original = implementation(path)
    if program.count(original) != 1:
        raise ValueError(f"expected one unchanged source for {path}")
    offset = program.index(original)
    end = offset + len(original)
    # Capture all lexical references. Extra identifiers in comments,
    # literals and field names only make the rebuilt unit larger.
    blocks, names = {}, set()
    matches = list(DECL.finditer(program))
    for i, match in enumerate(matches):
        key = match[1]
        if key in blocks:
            raise ValueError(f"duplicate declaration {key}")
        if offset <= match.start() < end:
            names.add(key)
        stop = matches[i+1].start() if i+1<len(matches) else len(program)
        blocks[key] = program[match.start():stop]
    keyset = set(blocks)
    deps = {k:set(re.findall(r"\b\w+\b", body)) & keyset for k, body in blocks.items()}
    callers = {k:set() for k in deps}
    for owner, refs in deps.items():
        for ref in refs:
            callers[ref].add(owner)
    affected = transitive(names, callers)
    needed = transitive(affected, deps)
    if not names or not any(re.match(r"(?:@export_abi|pub fn )",blocks[k]) for k in affected):
        raise ValueError(f"no exported consumer of {path}")
    head = program[:matches[0].start()]
    cold, hot = [head], [head]
    for key, block in blocks.items():
        if key not in affected:
            cold.append(block)
        if key in needed:
            if key not in affected:
                block = re.sub(r"^(?:@export_abi\n)?(?:pub )?fn ", "fn ", block)
            hot.append(block)
    # Keep the exact target bytes including any leading comments.
    start = matches[next(i for i,m in enumerate(matches) if m[1] in names)].start()
    prefix = program[offset:start]
    hot = "".join(hot)
    if prefix and original not in hot:
        body = original[len(prefix):]
        if not prefix.lstrip().startswith("//") or hot.count(body)!=1:
            raise ValueError(f"unexpected prelude in {path}")
        hot = hot.replace(body, original, 1)
    if hot.count(original)!=1:
        raise ValueError(f"missing implementation {path}")
    def imports(unit):
        if "AtRequiredLinks" not in unit[len(head):]:
            return unit[len(head):]
        return unit
    return imports("".join(cold)), imports(hot)


def implementation(path):
    # The shared import occurs just once at the head of the joined source.
    return path.read_text().replace('from "types.lsrk" import AtRequiredLinks\n', "")


def prepare(work, program, path, compiler):
    """Compile the independent exports. The caller checks the pair before seeding."""
    import subprocess
    from link_tests import install_types
    fixed, changing = split(program, path)
    before, after = changing.split(implementation(path))
    folder = work / "parts" / path.stem
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "before").write_text(before)
    (folder / "after").write_text(after)
    (folder / "fixed.lsrk").write_text(fixed)
    install_types(folder)
    with (folder / "build.log").open("w") as log:
        subprocess.run([compiler, "build", "fixed.lsrk", "--release", "--lean",
                        "--static-lib", "fixed.a", "--emit-abi", "abi"],
                       cwd=folder, stdout=log, stderr=subprocess.STDOUT, check=True)


def trial(work, path):
    folder = work / "parts" / path.stem
    changing = (folder / "before").read_text() + implementation(path) + (folder / "after").read_text()
    return changing, folder / "fixed.a"


def verify_exports(original, fixed, changed):
    """Reject a missing, duplicate or extra export before seeding a fault."""
    import subprocess
    import sys
    def exports(path):
        option = "-U" if sys.platform == "darwin" else "--defined-only"
        raw = subprocess.check_output(["nm", "-g", option, path], text=True)
        return {cols[-1] for line in raw.splitlines() if len(cols := line.split()) == 3}

    complete = exports(original)
    a, b = exports(fixed), exports(changed)
    if not complete or not b or a & b or a | b != complete:
        raise RuntimeError(f"partition changed exports in {fixed.parent.name}")
