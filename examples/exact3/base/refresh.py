"""Report or refresh a single vendor/base tree using local published snapshots."""
import argparse
from pathlib import Path
import re
import shutil
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--write", action="store_true", help="copy known files and required siblings")
    parser.add_argument("--replace-edited", action="store_true", help="also overwrite edits to known K files")
    args = parser.parse_args()
    root = args.directory.resolve(strict=True)
    snapshots = sorted(Path(__file__).resolve().with_name("snapshot").glob("[0-9][0-9][0-9]"))
    latest = snapshots[-1]
    if root == latest.parent or latest.parent in root.parents:
        sys.exit("choose a vendored directory outside the snapshots")
    files = {p.relative_to(root) for p in root.rglob("*.lsrk")}
    if not files:
        sys.exit(f"{root}: no vendored K files")
    # Imports are siblings even when the snapshot stores the TOML files
    # one level below their base dependencies. libm is one joined unit.
    todo = list(files)
    while todo:
        name = todo.pop()
        src = latest / name
        if not src.is_file():
            sys.exit(f"{name}: no such file in {latest.name}, move local code out of vendor/base")
        required = {Path(s) for s in re.findall(r'^from "([^"]+\.lsrk)" import ', src.read_text(), re.M)}
        if name.parts[0] == "libm":
            required.update(p.relative_to(latest) for p in src.parent.glob("*.lsrk"))
            required.add(Path("libm/libm-LICENSE.txt"))
        todo.extend(required - files)
        files.update(required)
    changes = []
    edited = []
    for name in sorted(files):
        path = root / name
        if path.resolve() != path:
            sys.exit(f"{path}: refusing to follow a symlink")
        if not path.exists():
            status = "missing"
        else:
            data = path.read_bytes()
            matches = [s.name for s in snapshots if (s/name).is_file() and (s/name).read_bytes() == data]
            status = ",".join(matches) or "edited"
            if not matches:
                edited.append(name)
        print(f"{path}\t{status}")
        if not status.endswith(latest.name):
            changes.append(name)
    if edited and not args.replace_edited:
        sys.exit("save edited files outside vendor/base before using --write --replace-edited")
    if changes and not args.write:
        sys.exit(f"{len(changes)} files need {latest.name}")
    for name in changes:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(latest/name, path)
        if path.read_bytes() != (latest/name).read_bytes():
            sys.exit(f"{path}: copy did not match")
    print(f"{root}: {len(files)} files match {latest.name}, copied {len(changes)}")


if __name__ == "__main__":
    main()
