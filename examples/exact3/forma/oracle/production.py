"""Join the K sources without the Rust tree or a toolchain."""
from pathlib import Path
import re


def blob(name, data):
    encoded = "".join(f"\\x{b:02x}" for b in data)
    return f'const FORMA_{name}: Slice[u8]=b"{encoded}"\n'


def library():
    # Link the exact UTF-8 functions without pulling in Unicode case tables.
    text = Path("vendor/base/text.lsrk").read_text()
    utf = text[text.index("@export_abi\npub fn base_scalar"):text.index("// Case data")]
    # Snapshot 005 separates Unicode page flags from case mappings.
    for decl in ["const BASE_PAGES:", "const BASE_FLAGS:"]:
        utf += text[text.index(decl):].splitlines()[0] + "\n"
    for decl in ["fn base_flags(", "pub fn base_whitespace("]:
        utf += text[text.index(decl):].split("\n\n", 1)[0] + "\n\n"
    schema = Path("types.lsrk").read_text().replace("pub record", "record")
    number = Path("vendor/base/number.lsrk").read_text()
    digits = number[number.index("@export_abi\npub fn base_digits"):number.index("// Compare numerator plus upper margin")]
    parts = [schema, utf, digits]
    for entry in ["name", "selectors", "lex", "budget", "conditions", "grammar", "fmt"]:
        module = Path(f"core/{entry}.lsrk").read_text()
        parts.append(re.sub(r"(?m)^from .*\n", "", module))
    body = "\n".join(parts) + "\n"
    names = re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) (\w+)", body)
    assert len(names) == len(set(names)), "duplicate K name"
    calls = set(re.findall(r"\b((?:base|forma)_\w+)\(", body))
    assert not calls.difference(names), calls.difference(names)
    return body


def sources(group):
    folder = Path.cwd() / group
    order = folder / "JOIN.txt"
    if order.exists():
        return [folder / line.strip() for line in order.read_text().splitlines()
                if line.strip() and not line.lstrip().startswith("#")]
    # The first consumer lists the stable sibling modules it introduces.
    shared = folder / "SHARED"
    deps = [Path.cwd() / "shared" / f for f in shared.read_text().split()] if shared.is_file() else []
    return deps + sorted(p for p in folder.rglob("*.lsrk")
                  if not set(p.relative_to(folder).parts[:-1]) & {"oracle", "tests", "vendor", "fixtures"}
                  and not p.name.startswith(("test_", "smoke.")))


def assembly(files):
    from providers import select
    providers=list(dict.fromkeys(p.parent/"PROVIDERS" for p in files if (p.parent/"PROVIDERS").is_file()))
    pieces = [library()]
    if any(p.name=="generation.lsrk" and p.parent.name=="shared" for p in files):
        # Join the two-space vendor in the same indentation dialect.
        digest=Path("shared/vendor/base/digest.lsrk").read_text()
        pieces.append(re.sub(r"(?m)^(?:  )+",lambda m: "\t"*(len(m[0])//2),digest))
    if providers:
        pieces.append(select(providers, {"base_scalar", "base_validate", "base_whitespace", "base_flags", "base_digits"}))
    for p in files:
        code = p.read_text()
        if p.parent.name=="shared":
            code = code.replace("pub record ", "record ").replace("pub fn ", "fn ")
        pieces.append(re.sub(r"(?m)^from .*\n", "", code))
    body = "\n".join(pieces)
    names = re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) (\w+)", body)
    seen = set()
    for name in names:
        if name in seen:
            raise ValueError("duplicate joined declaration " + name)
        seen.add(name)
    plain = re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '', body)
    calls = set(re.findall(r"\b((?:base|forma)_\w+)\(", plain))
    assert not calls.difference(seen), sorted(calls.difference(seen))
    return body


def combined(files):
    # Public sibling APIs can have an external consumer before a local
    # group depends on them. Include each production module exactly once.
    siblings = sorted(p for p in (Path.cwd() / "shared").glob("*.lsrk")
                      if not p.name.startswith("test_") and p not in files)
    helpers=sorted(Path("shared/probe").glob("*.lsrk"))
    return assembly([*files, *siblings, *helpers])


def through(group):
    import csv
    with open("GROUPS.tsv") as f:
        order=[row["group"] for row in csv.DictReader(f,delimiter="\t")]
    if group=="core": return library()
    if group!="all": order=order[:order.index(group)+1]
    paths = [path for item in order[1:] for path in sources(item)]
    return combined(paths) if group=="all" else assembly(paths)


if __name__ == "__main__":
    import sys
    if len(sys.argv)>2: raise SystemExit("expected at most one group name")
    print(through(sys.argv[1] if len(sys.argv)>1 else "core"), end="")
