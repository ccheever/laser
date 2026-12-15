"""Build the complete production join without importing the Rust runner."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
from production import through


def vendor():
    # The lead's group mirror includes forma only. Retain the verified
    # hashes there and check against the publication in a full checkout.
    manifest = json.loads(Path("edit/oracle/vendor.json").read_text())
    root = Path("vendor/base")
    snapshots = Path("../base/snapshot")
    files = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()}
    assert files == set(manifest["files"])
    if snapshots.exists():
        latest = max(snapshots.glob("[0-9][0-9][0-9]"))
        assert latest.name == manifest["snapshot"], latest
    for name, expected in manifest["files"].items():
        data = (root / name).read_bytes()
        assert hashlib.sha256(data).hexdigest() == expected, name
        if snapshots.exists():
            assert (latest / name).read_bytes() == data, name
        print(name, "matches base", manifest["snapshot"], flush=True)
    return dict(snapshot=manifest["snapshot"], checked=len(files))


def main():
    vendor()
    dest = Path(os.environ["CARGO_TARGET_DIR"]) / "forma-edit-standalone"
    dest.mkdir(parents=True, exist_ok=True)
    source = dest / "edit.lsrk"
    source.write_text(through("edit"))
    result = {"sha256": hashlib.sha256(source.read_bytes()).hexdigest()}
    for target in ("native64", "wasm32"):
        args = ["--static-lib", dest / "libedit.a"] if target == "native64" else [
            "--target=wasm32", "--wasm-ld-arg", "-zstack-size=1048576", "-o", dest / "edit.wasm"]
        data = json.loads(subprocess.check_output(
            [os.environ["LASER"], "build", source, "--release", "--lean", "--json", *args]))
        assert data["ok"] and data["verification_mode"] == "lean4", target
        result[target] = data["verification_mode"]
    print(json.dumps(result))


if __name__ == "__main__":
    main()
