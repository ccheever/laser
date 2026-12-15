"""Keep the exact transitive vendor declarations used by the rotation join."""
import re
from pathlib import Path

math = Path("vendor/game/math")
core = Path("vendor/game/physics/core")
def schema():
    return "\n".join((p / "types.lsrk").read_text() for p in (math, core, Path(".")))

def library(extra=""):
    parts = [Path("rotation") / item for item in Path("rotation/join").read_text().split()]
    body = "\n".join(p.read_text() for p in parts)
    deps = {}
    for module, files in [(math, ["turn", "scalar", "shader_fns", "mix", "vector"]), (core, ["math", "wide"])]:
        for name in files:
            source = (module / (name + ".lsrk")).read_text()
            for part in re.split(r"(?m)(?=^(?:pub )?fn )", source):
                match = re.match(r"(?:pub )?fn (\w+)", part)
                if match:
                    assert match[1] not in deps
                    deps[match[1]] = part.removesuffix("@export_abi\n")
    def calls(s):
        return set(re.findall(r"\b(?:gm|pc)_\w+(?=\()", s))
    used = calls(body+extra)
    while unseen := set().union(*(calls(deps[f]) for f in used)) - used:
        used.update(unseen)
    return "\n".join([schema(), *(v for k, v in deps.items() if k in used), body])

if __name__ == "__main__":
    print(library())
