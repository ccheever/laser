"""Expose private stock readers to the test input harvester."""
from pathlib import Path
import re

local = Path("dtcg/oracle")


def prepare(c, stock):
    pass


def instrument(c, dst, example):
    path = dst / "import/dtcg.rs"
    code = path.read_text()
    for name in ("segment","ident","kind","target","legacy","is_token","token_like","alias","extended","tokens"):
        code,n = re.subn(r"^fn "+name+r"\b", "pub(crate) fn "+name, code, flags=re.M)
        assert n==1, name
    start=code.index("struct Def {")
    end=code.index("\n}",start)
    fields=re.sub(r"^    (\w+):",r"    pub(crate) \1:",code[start:end],flags=re.M)
    code=code[:start]+"pub(crate) "+fields+code[end:]
    c.write(path, code.replace("enum Kind {", "pub(crate) enum Kind {"))
    wire = Path("themes/oracle/json.rs").read_text()
    wire = wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    return example.replace("// JSON tree encoder", wire)
