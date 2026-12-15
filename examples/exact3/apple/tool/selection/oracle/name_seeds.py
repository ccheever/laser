"""Change only the published key or recipe bytes and re-run the full matrix."""
import json
from pathlib import Path
import matrix


def changes():
    for word in ("exact_origin_links_create_flat", "exact_origin_links_create_projected",
                 "exact_origin_links_create_notebook", "projected-order", "notebook-write-stamps"):
        yield "origin.lsrk", word, word[:-1]+"?"
    yield "wire_registry.lsrk", "requests_account ", "requests_accoun? "
    yield "wire_registry.lsrk", "list_seek ", "list_see? "
    yield "wire_registry.lsrk", "selected!=count", "false"


def trials(program):
    results = {}
    for name, old, new in changes():
        unit = Path(name).read_text()
        if program.count(unit) != 1 or unit.count(old) != 1:
            raise RuntimeError(f"ambiguous change {name} {old}")
        altered = program.replace(unit, unit.replace(old, new))
        status = matrix.once(altered)
        if status != 1:
            raise RuntimeError((name, old, status))
        results[old.strip()] = status
    return results


if __name__ == "__main__":
    matrix.compile_checker()
    if matrix.once() != 0:
        raise RuntimeError("unmodified selection comparison failed")
    print(json.dumps(trials(matrix.source()), indent=2))
