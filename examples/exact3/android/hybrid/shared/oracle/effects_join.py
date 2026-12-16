"""Test the segmented extensions with the actual effects release."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def main():
    source = Path.cwd()
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        base = Path(tmp) / "examples/exact3"
        root = base / "android/hybrid"
        work = Path(tmp) / "check"
        work.mkdir()
        root.mkdir(parents=True)
        for file in ("GROUPS.tsv", "types.lsrk"):
            shutil.copyfile(source/file, root/file)
        for directory in ("vendor", "oracle", "shared", "effects"):
            shutil.copytree(source/directory, root/directory)
        (base/"base").symlink_to((source/"../../base").resolve())
        manifest = root/"effects/join.txt"
        entries = manifest.read_text().splitlines()
        for kind in ("chunks", "issue", "dispatch", "outbound", "rollover"):
            path = f"../shared/{kind}_api.lsrk"
            if path not in entries:
                entries.append(path)
        manifest.write_text("\n".join(entries)+"\n")
        subprocess.run([sys.executable, "oracle/group.py", "effects", "build"],
                       cwd=root, env=dict(os.environ, TMPDIR=str(work)), check=True)
        subprocess.run(["rustc", "--edition=2021", "-O", "shared/oracle/effects_join.rs",
                        "-L", str(work), "-l", "static=fields", "-o", str(work/"compare")],
                       cwd=root, env=dict(os.environ, AH_ABI=str(work/"abi")), check=True)
        subprocess.run([work/"compare"], cwd=work, check=True)


if __name__ == "__main__":
    main()
