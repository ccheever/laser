"""Identify published snapshots by file content, independent of the local label."""
import os
from pathlib import Path

def verify(root):
    folder = Path(os.environ.get("AT_BASE_SNAPSHOTS", root.parents[1] / "base/snapshot"))
    releases = sorted(p for p in folder.iterdir() if p.is_dir() and p.name.isdigit())
    if not releases:
        raise ValueError(f"no published base releases under {folder}")
    checked = {}
    for tree in sorted(root.glob("**/vendor/base")):
        for file in sorted(tree.rglob("*.lsrk")):
            rel = file.relative_to(tree)
            if rel.parts[0].isdigit():
                rel = Path(*rel.parts[1:])
            data = file.read_bytes()
            matches = [r.name for r in releases if (r / rel).is_file() and (r / rel).read_bytes() == data]
            name = file.relative_to(root).as_posix()
            if not matches:
                raise ValueError(f"{name} does not match any published base snapshot")
            print(f"{name} matches base {matches[-1]}", flush=True)
            checked[name] = matches[-1]
    if not checked:
        raise ValueError("no vendored base sources found")
    return checked

if __name__ == "__main__":
    verify(Path(__file__).resolve().parents[1])
