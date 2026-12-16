"""Optional local reuse of successful, independent group runs.

The default check never consults this directory. The joined package,
the shared modules and the lead are never eligible.
"""
import hashlib
import os
from pathlib import Path
import platform
import shutil
import sys
import tempfile


def add(digest, label, content):
    digest.update(label.encode() + b"\0" + hashlib.sha256(content).digest())


def files(digest, directory, label, exclude=()):
    for path in sorted(directory.rglob("*")):
        name = path.relative_to(directory).as_posix()
        if path.is_file() and name not in exclude and "__pycache__" not in path.parts:
            add(digest, label + "/" + name, path.read_bytes())


class Independent:
    def __init__(self, root, work):
        self.root = root
        self.cache = work / "independent"
        self.cache.mkdir(exist_ok=True)
        self.common = h = hashlib.sha256()
        for name in ("K_PIN", "EXACT3_PIN", "RUSTFLAGS", "RUST_TREE", "CARGO_TARGET_DIR",
                     "CARGO_PROFILE_TEST_DEBUG","RUSTUP_TOOLCHAIN", "PATH", "CC", "CFLAGS"):
            add(h, name, os.environ.get(name, "").encode())
        add(h, "host", platform.platform().encode())
        for tool in (os.environ["LASER"], os.environ["LASER_LEAN_CHECK"], sys.executable,
                     "node", "bash", "cargo", "rustc", "cc"):
            path = shutil.which(tool)
            if path:
                add(h, tool, Path(path).read_bytes())
        # Staffing is parent bookkeeping. A standalone check depends
        # on group order, directory name, paths and prerequisites only.
        manifest = (root / "GROUPS.tsv").read_bytes().splitlines()
        add(h, "GROUPS.tsv", b"\n".join(b"\t".join(line.split(b"\t")[:3]) for line in manifest))
        for name in ("types.lsrk", "check.sh"):
            add(h, name, (root / name).read_bytes())
        for name in ("oracle", "vendor"):
            files(h, root / name, name)
        files(h, Path(os.environ["RUST_TREE"]), "reference")
        files(h, root / "../../base/snapshot", "base")
        # These are installed by the common bridge and release composer.
        # The standalone shared test harness runs every time.
        for name in ("diagnostic.py", "diagnostic.rs", "labels.py"):
            add(h, name, (root / "shared/oracle" / name).read_bytes())

    def key(self, group, join):
        h = self.common.copy()
        source = self.root / group
        files(h, source, group, exclude=("evidence.json",))
        # Compose the actual standalone K release. This includes definitions
        # spliced from a provider as well as direct and nested sibling imports.
        with tempfile.TemporaryDirectory(dir=self.cache) as tmp:
            directory = Path(tmp)
            join(directory, [group])
            files(h, directory, "release")
        # The adapter's shared host loans are explicit in each setup.py.
        setup = source / "oracle/setup.py"
        if setup.is_file():
            text = setup.read_text()
            for item in (self.root / "shared/oracle").glob("*.rs"):
                if item.name in text:
                    add(h, item.name, item.read_bytes())
        return h.hexdigest()

    def restore(self, key, destination):
        record = self.cache / key
        if not record.is_file():
            return False
        digest, _, raw = record.read_bytes().partition(b"\n")
        if digest != hashlib.sha256(key.encode()+raw).hexdigest().encode():
            return False
        destination.write_bytes(raw)
        return True

    def save(self, key, source):
        raw = source.read_bytes()
        digest = hashlib.sha256(key.encode()+raw).hexdigest().encode()
        with tempfile.NamedTemporaryFile(dir=self.cache, delete=False) as tmp:
            tmp.write(digest + b"\n" + raw)
        Path(tmp.name).replace(self.cache / key)
