"""Resolve Rust artifacts by their Cargo target names."""
import json
from pathlib import Path


def cargo_libraries(log):
    libs={}
    for line in log.splitlines():
        if line.startswith("{"):
            item=json.loads(line)
            if item.get("reason")=="compiler-artifact":
                for filename in item["filenames"]:
                    if filename.endswith(".rlib"):
                        libs[item["target"]["name"]]=Path(filename)
    assert set(libs)=={"exact_num","libm","exact_color","exact_motion"}, libs
    return libs
