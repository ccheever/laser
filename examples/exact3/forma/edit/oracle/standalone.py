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
    # R13: every vendored base file must equal the newest published
    # snapshot byte for byte; labels are never compared. Without the
    # snapshots (the lead's group mirror) the recorded hashes stand in.
    manifest = json.loads(Path("edit/oracle/vendor.json").read_text())
    root = Path("vendor/base")
    snapshots = sorted(Path("../base/snapshot").glob("[0-9][0-9][0-9]"))
    files = sorted(p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file())
    assert files, "no vendored base files"
    if not snapshots:
        assert files == sorted(manifest["files"]), "vendored file set changed"
        for name in files:
            data = (root / name).read_bytes()
            assert hashlib.sha256(data).hexdigest() == manifest["files"][name], name
            print(name, "matches the recorded hash (no snapshots in this checkout)", flush=True)
        return dict(snapshot="recorded hashes", checked=len(files))
    latest = snapshots[-1]
    for name in files:
        data = (root / name).read_bytes()
        equal = [s.name for s in snapshots if (s / name).is_file() and (s / name).read_bytes() == data]
        assert equal, name + " equals no published base snapshot"
        assert latest.name in equal, f"{name} equals snapshot {equal[-1]}, not the newest {latest.name}: re-vendor"
        print(name, "equals base snapshot", latest.name, flush=True)
    return dict(snapshot=latest.name, checked=len(files))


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
