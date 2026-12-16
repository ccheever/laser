"""Give each directed edit its own implementation and tests in one Laser run.

Only the unmodified dependencies are shared. A link or process failure
cannot count as rejecting a mutant. Require a named Pilot failure for
every variant and successful execution of both native test drivers.
"""
from pathlib import Path
import re


def batch(name, body, changes):
    from mutate import source
    local = source("strings" if name == "text" else name)
    assert body.endswith(local)
    prefix = body[:-len(local)]
    sections = [prefix]
    groups = []
    for i,(old,new,tests) in enumerate(changes):
        assert old in local and old not in prefix and old != new, (name,old)
        program = local.replace(old,new,1)+tests
        definitions = re.findall(r"^(?:pub )?(?:fn|record|sum|const) (\w+)",program,re.M)
        names = {s: (f"test_m{i}_"+s[5:] if s.startswith("test_") else f"M{i}_"+s)
                 for s in definitions}
        group = {v for s,v in names.items() if s.startswith("test_")}
        assert len(group) == tests.count("pub fn test_ibx_") > 0
        # Never change a string literal, including a byte in a Rust vector.
        joined = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*|\b[A-Za-z_]\w*\b',
                        lambda m: names.get(m[0],m[0]),program)
        sections.append(joined)
        groups.append(group)
    return "\n".join(sections), groups


def check(verdict, groups):
    assert not verdict["ok"] and not verdict["fuel_exhausted"]
    assert sorted(verdict["arms"]) == ["native-asan-ubsan","native-o3","pilot"]
    assert verdict["passed"] + verdict["failed"] == sum(map(len,groups))
    failures = set()
    for result in verdict["failures"]:
        assert result["o3_success"] and result["checked_success"], result
        name = result["test"]
        if result["pilot"] != "Ok(1)" and all(
                result[arm].startswith(name+" ") and result[arm] != name+" 0 1"
                for arm in ("native-o3","native-asan-ubsan")):
            failures.add(name)
    for group in groups:
        assert failures & group, f"no common failure for {min(group)}"
    return [min(failures & group) for group in groups]
