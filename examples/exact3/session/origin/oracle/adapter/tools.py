"""Expose the pinned Darwin tools from local cache artifacts in scratch."""
import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import tarfile


def configure(build):
    if os.environ.get("EXACT_TS_TOOLS_DIR"):
        return "configured"
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        return "default"
    home = Path.home()
    native = "exact/ts-tools/esbuild-0.28.2-tsc-7.0.2"
    if any((p / native).is_dir() for p in (Path(os.getenv("XDG_CACHE_HOME") or home/".cache"), home/".cache")):
        return "default"
    checker = home / ".bun/install/cache/@typescript/typescript-darwin-arm64@7.0.2@@@1"
    program = checker / "lib/tsc"
    if not program.is_file() or not os.access(program, os.X_OK):
        return "default"
    info = json.loads((checker / "package.json").read_text())
    if (info["name"], info["version"]) != ("@typescript/typescript-darwin-arm64", "7.0.2"):
        return "default"
    # npm content-addressed cache. Read a single regular member, never
    # extract paths from the archive or run package installation scripts.
    digest = base64.b64decode("n4KqkOQrraxHJcgjM1RvwbigfQKIKJVpM7xp+KsxiyUSrRdIXnt73VhrPAx0fV44hgfmIVKjxMN9J1t5jySVkw==")
    h = digest.hex()
    archive = home / ".npm/_cacache/content-v2/sha512" / h[:2] / h[2:4] / h[4:]
    if not archive.is_file() or hashlib.sha512(archive.read_bytes()).digest() != digest:
        return "default"
    with tarfile.open(archive, "r:gz") as tar:
        meta = json.load(tar.extractfile("package/package.json"))
        if (meta["name"], meta["version"]) != ("@esbuild/darwin-arm64", "0.28.2"):
            return "default"
        entry = tar.getmember("package/bin/esbuild")
        assert entry.isfile()
        binary = tar.extractfile(entry).read()
    dest = build / "ts-tools"
    (dest / "bin").mkdir(parents=True, exist_ok=True)
    (dest / "lib").mkdir(exist_ok=True)
    bundler = dest / "bin/esbuild"
    assert not bundler.is_symlink()
    bundler.write_bytes(binary)
    bundler.chmod(0o755)
    link = dest / "lib/tsc"
    if not link.is_symlink():
        link.symlink_to(program)
    assert link.resolve() == program.resolve()
    os.environ["EXACT_TS_TOOLS_DIR"] = str(dest.resolve())
    return "cached Darwin arm64 esbuild 0.28.2 and tsc 7.0.2"
