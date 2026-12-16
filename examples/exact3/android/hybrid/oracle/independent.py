"""Optional local reuse of successful, independent group runs.

The default check never consults this directory. A receipt is reusable
only after checking the compiler, platform, tools and source inputs.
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
        # Staffing is independent of test inputs. Bind all other columns,
        # including the ordering and the complete dependency list.
        manifest = (root/"GROUPS.tsv").read_text().splitlines()
        add(h, "assignment", "\n".join(line.rsplit("\t",1)[0] for line in manifest).encode())
        for name in ("types.lsrk", "check.sh"):
            add(h, name, (root / name).read_bytes())
        for name in ("oracle", "vendor"):
            files(h, root / name, name)
        files(h, Path(os.environ["RUST_TREE"]), "reference")
        files(h, root / "../../base/snapshot", "base")
        files(h, root/"shared", "shared")
        files(h, root/"../../scene", "scene", exclude=("evidence.json",))

    def key(self, group, join, landed):
        h = self.common.copy()
        add(h, "scope", group.encode())
        if group == "shared":
            for name in ("SEAMS.tsv","motion/gestures.lsrk","motion/vendor/motion/types.lsrk"):
                add(h, name, (self.root/name).read_bytes())
            return h.hexdigest()
        selected = landed if group == "joined" else [group]
        for name in selected:
            source = self.root / name
            if group == "joined":
                # Standalone vector archives, cases and test scripts are never
                # read by the joined adapter. Include every adapter and helper,
                # plus the complete resolved release below.
                for path in sorted(source.rglob("*")):
                    if path.is_file() and (path.suffix in (".rs", ".py", ".sh", ".js")
                                           or path.name=="join.txt"):
                        if path.name!="contracts.py":
                            add(h, str(path.relative_to(self.root)), path.read_bytes())
                continue
            files(h, source, name, exclude=("evidence.json","coverage.csv","README.md",
                                          "research.md","NOTES.md","REPORT.md"))
        # Include every resolved sibling and private declaration in the key.
        with tempfile.TemporaryDirectory(dir=self.cache) as tmp:
            directory = Path(tmp)
            join(directory, selected)
            files(h, directory, "release")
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
