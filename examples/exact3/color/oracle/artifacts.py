"""Resolve both direct and transitive Rust inputs from Cargo's actual build."""
import json
from pathlib import Path


def flags(output, dependencies):
    libraries = {}
    dirs = set()
    for line in output.splitlines():
        if not line.startswith("{"):
            continue
        item = json.loads(line)
        if item["reason"] != "compiler-artifact":
            continue
        for file in map(Path, item["filenames"]):
            if file.suffix in (".rmeta", ".rlib"):
                dirs.add(file.parent)
            if file.suffix == ".rlib":
                libraries[item["target"]["name"]] = file
    args = []
    for dep in dependencies:
        args.extend(["--extern", f"{dep}={libraries[dep]}"])
    return [*args, *(f"-Ldependency={d}" for d in sorted(dirs))]
