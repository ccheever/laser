"""Refuse modified or superseded copies of base and peer K sources."""
from pathlib import Path


def check_base(root):
    snapshots = next(parent / "base/snapshot" for parent in root.parents
                     if (parent / "base/snapshot").is_dir())
    versions = sorted((p for p in snapshots.iterdir() if p.name.isdigit()),
                      key=lambda p: int(p.name), reverse=True)
    latest = versions[0]
    vendor = root / "vendor/base"
    expected = {root / f for f in (root / "order").read_text().splitlines()
                if f.startswith("vendor/base/")}
    actual = {f for f in vendor.rglob("*") if f.is_file()}
    if not expected or actual != expected:
        raise ValueError(f"{root.name} base file list differs from order")
    for f in sorted(actual):
        contents = f.read_bytes()
        match = next((p.name for p in versions if (p / f.name).is_file()
                      and (p / f.name).read_bytes() == contents), None)
        print(root.name, f.relative_to(root), "matches", match, flush=True)
        if match != latest.name:
            raise ValueError(f"{f.name} must match base {latest.name}")
    check_peers(root, snapshots.parent.parent)
    return latest.name


def check_peers(root, exact):
    # Preserve the source path under each provider, including nested
    # vendor paths such as the session host's SHA implementation.
    providers = {
        "host": "session/host", "session": "session", "scene": "scene",
        "diag": "diag", "engine": "engine/api", "style": "engine/style/api",
        "studio": "studio/api", "web": "web",
    }
    vendor = root/"vendor"
    files = {path.relative_to(vendor) for path in vendor.rglob("*")
             if path.is_file() and path.relative_to(vendor).parts[0] != "base"}
    expected = set((root/"oracle/peers.txt").read_text().splitlines())
    if not expected or files != {Path(name) for name in expected}:
        raise ValueError(f"{root.name} peer file inventory changed")
    for rel in sorted(files):
        group, *parts = rel.parts
        peer = exact/providers[group]/Path(*parts)
        if not peer.is_file() or peer.read_bytes() != (vendor/rel).read_bytes():
            raise ValueError(f"{rel} must match {peer.relative_to(exact)}")
    print(root.name, len(files), "vendored peer files match their providers", flush=True)
