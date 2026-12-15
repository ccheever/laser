"""Emit one rustc argument per line, following Cargo's artifact messages."""
import json
from pathlib import Path
import sys

libraries = {}
search = set()
for line in Path(sys.argv[1]).read_text().splitlines():
    msg = json.loads(line)
    if msg["reason"] != "compiler-artifact":
        continue
    for file in map(Path, msg["filenames"]):
        if file.suffix in (".rlib", ".dylib", ".so"):
            search.add(file.parent)
            libraries[msg["target"]["name"]] = file
for path in sorted(search):
    print("-Ldependency=" + str(path))
for spec in sys.argv[2:]:
    alias, _, name = spec.partition("=")
    print("--extern")
    print(alias + "=" + str(libraries[name or alias]))
