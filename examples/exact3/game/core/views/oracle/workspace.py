"""Restrict a scratch game workspace to the two tested packages and their graph.

Cargo resolves even unrelated members' dev-dependencies under --locked.
Keep both roots intact, drop only *other* packages' dev-dependencies and
select the corresponding stanzas from the original lock, without resolving
versions. Cargo checks the resulting graph under --offline --locked.
"""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess

source = Path(os.environ["RUST_TREE"])
root = Path(os.environ["TMPDIR"]) / "integrated"
shutil.copytree(source, root, symlinks=True)
game = root / "game"
manifest = game / "Cargo.toml"
# Use the game's pinned Bun (the audit Mac ships Python 3.9).
read_graph = """
import {readFileSync} from "node:fs";
const read = path => Bun.TOML.parse(readFileSync(path,"utf8"));
const paths = read("Cargo.toml").workspace.members;
const crates = paths.map(p => [p, read(p+"/Cargo.toml")]);
console.log(JSON.stringify([crates, read("Cargo.lock").package]));
"""
crates, packages = json.loads(subprocess.check_output(
    [os.environ.get("BUN") or "bun", "-e", read_graph], cwd=game))
members = {pkg["package"]["name"]: path for path, pkg in crates}
manifests = dict(crates)

roots = {"exact-game-core", "exact-game-camera"}
todo = list(roots)
deps = {}
while todo:
    name = todo.pop()
    if name in deps:
        continue
    cargo = game / members[name] / "Cargo.toml"
    text = cargo.read_text()
    if name not in roots:
        text = re.sub(r"(?ms)^\[(?:target\.[^\n]*\.)?dev-dependencies\]\n.*?(?=^\[|\Z)", "", text)
        cargo.write_text(text)
    package = manifests[members[name]]
    assert package["package"]["name"] == name
    deps[name] = {dep for group in [package, *package.get("target", {}).values()]
                  for kind in ("dependencies", "dev-dependencies", "build-dependencies")
                  if name in roots or kind != "dev-dependencies"
                  for dep in group.get(kind, {})}
    todo.extend(deps[name] & members.keys())

paths = sorted(members[name] for name in deps)
manifest.write_text(re.sub(r"(?m)^members = .*", "members = " + json.dumps(paths), manifest.read_text()))
lock = game / "Cargo.lock"
header, *blocks = lock.read_text().split("[[package]]\n")
assert len(blocks) == len(packages)
index = {}
for package, block in zip(packages, blocks):
    name = package["name"]
    index[name + " " + package["version"]] = (package, block)
    index[name] = (package, block) if name not in index else None

todo = list(roots)
chosen = {}
while todo:
    package, block = index[todo.pop()]
    name = package["name"]
    key = name, package['version']
    if key in chosen:
        continue
    edges = package.get("dependencies", [])
    # Only unrelated members enable serde’s optional derive feature.
    if name == "serde":
        edges = [edge for edge in edges if edge != "serde_derive"]
    if name in deps:
        edges = [e for e in edges if e.split()[0] in deps[name]]
        assert {e.split()[0] for e in edges} == deps[name]
    chosen[key] = block, edges
    todo.extend(edges)
names = [key[0] for key in chosen]
assert "x11rb" not in names
with lock.open("w") as out:
    out.write(header)
    for key in sorted(chosen):
        block, edges = chosen[key]
        out.write("[[package]]\n" + block.split("dependencies = [")[0].rstrip() + "\n")
        if edges:
            out.write("dependencies = [\n")
            for edge in edges:
                dep = edge.split()[0]
                out.write(' "' + (edge if names.count(dep) > 1 else dep) + '",\n')
            out.write("]\n")
        out.write("\n")
