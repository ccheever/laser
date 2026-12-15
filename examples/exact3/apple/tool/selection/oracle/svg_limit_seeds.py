"""Check the SVG record count, including the zero-cost root, after a build."""
import json
from pathlib import Path
import matrix


def check():
    original = Path("svg_roots.lsrk").read_text()
    program = matrix.source()
    matrix.compile_checker()
    if program.count(original) != 1 or matrix.once() != 0:
        raise RuntimeError("unaltered SVG replay failed")
    results = {}
    for name, old, new in (
        ("early", "count>=65535", "count>=65534"),
        ("late", "count>=65535", "count>=65536"),
        ("omit", "count+=1", "count+=0"),
        ("double", "count+=1", "count+=2"),
        ("root", "if top.site!=root:\n", "if true:\n"),
        ("none", "if top.site!=root:\n", "if false:\n"),
    ):
        if original.count(old) != 1:
            raise RuntimeError(f"ambiguous SVG change {name}")
        changed = program.replace(original, original.replace(old, new))
        result = matrix.once(changed)
        if result != 1:
            raise RuntimeError((name, result))
        results[name] = result
    return results


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
