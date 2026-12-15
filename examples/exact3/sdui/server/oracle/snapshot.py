"""Every vendored base file must match the latest published snapshot."""
from pathlib import Path


def verify():
    root = Path("vendor/base")
    snapshots = sorted(p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit())
    latest = snapshots[-1]
    files = {}
    for file in sorted(root.rglob("*")):
        if not file.is_file():
            continue
        name = file.relative_to(root)
        data = file.read_bytes()
        match = next((p.name for p in reversed(snapshots)
                      if (p / name).is_file() and (p / name).read_bytes() == data), None)
        print("base", name, match or "unpublished", flush=True)
        files[str(name)] = match
    stale = [name for name, match in files.items() if match != latest.name]
    if not files or stale:
        raise SystemExit(f"Expected base snapshot {latest.name}, stale or edited files {stale}")
    return dict(snapshot=latest.name, files=len(files))


if __name__ == "__main__":
    verify()
