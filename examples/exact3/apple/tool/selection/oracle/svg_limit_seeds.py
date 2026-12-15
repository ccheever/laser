"""Check independent SVG node and paint counts after a selection build."""
import json
from pathlib import Path
import matrix


def changes():
    for file, counter in (("svg_roots", "count"), ("svg_paint", "dynamic")):
        for key, before, after in (
            ("early", ">=65535", ">=65534"),
            ("late", ">=65535", ">=65536"),
            ("omit", "+=1", "+=0"),
            ("double", "+=1", "+=2"),
        ):
            yield file, key, counter+before, counter+after
    for key, flag in (("root", "true"), ("none", "false")):
        yield "svg_roots", key, "if top.site!=root:\n", "if "+flag+":\n"


def check():
    program = matrix.source()
    matrix.compile_checker()
    if matrix.once() != 0:
        raise RuntimeError("unaltered SVG replay failed")
    results = {}
    for file, key, old, new in changes():
        original = Path(file+".lsrk").read_text()
        if program.count(original) != 1 or original.count(old) != 1:
            raise RuntimeError(f"ambiguous SVG change {file} {key}")
        changed = program.replace(original, original.replace(old, new))
        result = matrix.once(changed)
        if result != 1:
            raise RuntimeError((file, key, result))
        results.setdefault(file, {})[key] = result
    return results


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
