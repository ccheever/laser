"""Retain verification counts from the isolated checks without writing into group directories."""
import json
from run import compiler_pin, groups, here, pin, rust_pin, scratch


def summarize():
    result = {}
    for group in groups.inventory():
        if group == "core" or not (here/group/"check.sh").is_file():
            continue
        stage = scratch/"group_checks"/group
        path = stage/"examples/exact3/text/engine"/group/"evidence.json"
        data = json.loads(path.read_text())
        assert data["ok"] and data["compiler_pin"] == pin and data["rust_pin"] == rust_pin
        one, two = (data["rungs"][r] for r in ("1","2"))
        result[group] = dict(lean=one["lean"], commands=one["commands"],
                             wasm=one["wasm"], passed_per_arm=two["passed_per_arm"],
                             vector_sha256=two["sha256"])
        if group == "itemize":
            result[group]["storage"] = one["storage"]
    assert compiler_pin()==pin
    doc = dict(compiler_pin=pin, rust_pin=rust_pin, checks=result)
    (here/"group-lean.json").write_text(json.dumps(doc,indent=2)+"\n")


if __name__ == "__main__":
    summarize()
