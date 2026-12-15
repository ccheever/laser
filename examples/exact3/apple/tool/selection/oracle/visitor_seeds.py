"""Verify early success, initial state and callback requests against all inputs."""
import json
from pathlib import Path
import matrix


def check():
    program = matrix.source()
    original = Path("viewport.lsrk").read_text()
    if program.count(original) != 1 or matrix.once() != 0:
        raise RuntimeError("unaltered visitor failed")
    results = {}
    for name, old, new in (
        ("stop", "if accepted:", "if not accepted:"),
        ("initial", "if cursor[1]==0: return 3", "if cursor[1]!=0: return 3"),
        ("request", "edit cursor:): return 2", "edit cursor:): return 0"),
    ):
        if original.count(old) != 1:
            raise RuntimeError(f"ambiguous visitor change {name}")
        changed = program.replace(original, original.replace(old, new))
        result = matrix.once(changed)
        if result != 1:
            raise RuntimeError((name, result))
        results[name] = result
    return results


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
