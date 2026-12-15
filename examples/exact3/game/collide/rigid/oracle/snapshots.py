"""Check the shared K sources before joining them, including in build-only mode."""
import hashlib
from pathlib import Path


def verify_base(modules):
    vendor = Path("vendor/base")
    root = Path("../../../base/snapshot")
    pinned = {}
    for line in Path("oracle/base.sha256").read_text().splitlines():
        digest, path = line.split()
        pinned[vendor / path] = digest

    files = {f for f in vendor.rglob("*") if f.is_file()}
    joined = {Path(p) for p in modules if vendor in Path(p).parents}
    if not files or files != joined:
        raise SystemExit(f"vendor/base and modules disagree: {files ^ joined}")

    snapshots = sorted((p for p in root.iterdir() if p.is_dir() and p.name.isdigit()),
                       key=lambda p: int(p.name)) if root.is_dir() else []
    if root.exists() and not snapshots:
        raise SystemExit(f"No numbered snapshots in {root}")

    matches = {}
    for path in sorted(files):
        version, name = path.relative_to(vendor).parts
        data = path.read_bytes()
        if snapshots:
            match = next((p.name for p in reversed(snapshots)
                          if (p / name).is_file() and (p / name).read_bytes() == data), None)
            if match is None:
                raise SystemExit(f"{path} matches no published base snapshot")
            print(f"{path} matches base snapshot {match}", flush=True)
            if match != snapshots[-1].name or version != match:
                raise SystemExit(f"{path} is stale, expected snapshot {snapshots[-1].name}")
        # A standalone crate copy can still check the published file hashes.
        if hashlib.sha256(data).hexdigest() != pinned.get(path):
            raise SystemExit(f"{path} differs from the pinned base snapshot in oracle/base.sha256")
        if not snapshots:
            print(f"{path} matches base snapshot {version} (pinned SHA-256)", flush=True)
        matches[str(path)] = version
    if files != set(pinned):
        raise SystemExit(f"Missing base files: {set(pinned) - files}")
    return dict(method="byte comparison and SHA-256" if snapshots else "SHA-256", files=matches)
