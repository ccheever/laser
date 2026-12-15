"""Exercise refresh.py on published K files without touching any consumer."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile


base = Path(__file__).resolve().parents[1]
releases = sorted((base / "snapshot").glob("[0-9][0-9][0-9]"))
latest = releases[-1]


def run(directory, *flags, success=True):
    result = subprocess.run([sys.executable, base / "refresh.py", *flags, directory],
                            text=True, capture_output=True)
    assert (result.returncode == 0) == success, (result.stdout, result.stderr)
    return result.stdout


def signatures(root):
    return {(p.relative_to(root), line) for p in root.rglob("*.lsrk")
            for line in p.read_text().splitlines() if line.startswith("pub fn ")}


def check(root):
    current = signatures(latest)
    for release in releases:
        api = signatures(release)
        assert api <= current, api - current
        vendor = root / release.name
        for path in release.rglob("*.lsrk"):
            dst = vendor / path.relative_to(release)
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dst)
        # Only K files were copied. Even the latest math group needs a license.
        old = run(vendor, "--write")
        for line in old.splitlines():
            if "\t" in line:
                _, status = line.split("\t")
                assert status == "missing" or release.name in status.split(","), line
        assert "copied 0" in run(vendor)
        assert "copied 0" in run(vendor, "--write")
        for path in vendor.rglob("*"):
            if path.is_file():
                assert path.read_bytes() == (latest / path.relative_to(vendor)).read_bytes()
        if (vendor / "libm").exists():
            assert (vendor / "libm/libm-LICENSE.txt").is_file()
        if (vendor / "json.lsrk").exists():
            for name in ("text", "fields", "number", "radix", "pull"):
                assert (vendor / (name + ".lsrk")).is_file()
        print(release.name, len(api), "signatures retained")

    vendor = root / "001"
    text = vendor / "text.lsrk"
    fields = vendor / "fields.lsrk"
    fields.unlink()
    run(vendor, success=False)
    local = text.read_bytes() + b"// caller test\n"
    text.write_bytes(local)
    run(vendor, "--write", success=False)
    assert text.read_bytes() == local and not fields.exists()
    run(vendor, "--write", "--replace-edited")
    run(vendor)
    extra = vendor / "private.lsrk"
    extra.touch()
    run(vendor, "--write", success=False)
    extra.unlink()
    text.unlink()
    text.symlink_to(root / "unrelated")
    run(vendor, "--write", success=False)
    assert not (root / "unrelated").exists()
    print("missing dependency, edited copy, extra source and symlink refused")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        check(Path(tmp))
