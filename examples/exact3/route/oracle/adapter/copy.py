from pathlib import Path
import os, shutil

root = Path(os.environ["R"])
dest = Path(os.environ["S"]) / "integration"
if not dest.exists():
    shutil.copytree(root, dest, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
# serde_json already appears in the locked route dev-dependencies.
manifest = (root/"route/Cargo.toml").read_text()
manifest = manifest.replace('serde_json = "1.0"\n','').replace('[dependencies]\n','[dependencies]\nserde_json = "1.0"\n')
(dest/"route/Cargo.toml").write_text(manifest)
