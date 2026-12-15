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


if __name__ == "__main__":
    print(library(), end="")
