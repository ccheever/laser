"""Select the plan value decoder and its declaration dependencies."""
from pathlib import Path
import re


def source():
    paths = [Path("vendor/plan") / name for name in Path("plan_modules").read_text().split()]
    paths.extend([Path("../values/shape.lsrk"), Path("../values/bridge.lsrk")])
    defs = {}
    for path in paths:
        body = re.sub(r"(?m)^(?:from .* import .*|@export_abi)\n","",path.read_text())
        for part in re.split(r"(?m)(?=^(?:pub )?(?:fn|record|sum|const) \w+)",body):
            match = re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)", part)
            if match:
                assert match[1] not in defs
                defs[match[1]] = part
    entry = "plan_values_decode_abi"
    pending = [entry]
    seen = set(pending)
    while pending:
        words = set(re.findall(r"\b\w+\b",defs[pending.pop()]))
        names = words.intersection(defs)-seen
        pending.extend(names)
        seen.update(names)
    return "\n".join(("@export_abi\n" if name==entry else "")+body
                     for name,body in defs.items() if name in seen)
