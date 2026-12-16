"""Map stock root aliases to the joined symbols without another implementation."""
from pathlib import Path
import re


def exports(original, paths, symbols):
    body = original[original.index("pub mod animation;"):]
    modules = re.findall(r"^pub mod (\w+);$", body, re.M)
    assert set(modules) == {v.removesuffix(".rs").split("/")[0] for v in paths}
    statements = re.findall(r"pub use (\w+)::([^;]*);", body)
    names = set()
    for module, fields in statements:
        assert module in modules
        for field in fields.strip("{}\n ").split(","):
            if field.strip():
                parts = field.strip().split(" as ")
                names.add(parts[-1]+" ← "+module+"::"+parts[0])
    rows = dict(re.findall(r"^\| lib.rs \| `([^`]+ ← [^`]+)` \| `(\w+)`", Path("README.md").read_text(), re.M))
    assert rows.keys() == names, names.symmetric_difference(rows)
    assert not set(rows.values()).difference(symbols)
    assert not re.sub(r"pub (?:mod \w+|use [^;]+);", "", body).strip()
    return body, rows
