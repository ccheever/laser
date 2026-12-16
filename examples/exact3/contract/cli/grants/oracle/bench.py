"""Build the isolated reader pair without writing over verification evidence."""
from pathlib import Path
import os
import shutil
import subprocess

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]) / "cli-grants-bench"
work.mkdir(parents=True, exist_ok=True)
os.environ["TMPDIR"] = str(work)
for src in ("tokens", "keywords", "literals", "keys", "escape"):
    shutil.copy(root / (src + ".lsrk"), work)
shutil.copy(root.parent / "vendor/base/text.lsrk", work)
shutil.copy(root.parent / "vendor/base/radix.lsrk", work)
shutil.copy(Path(os.environ["RUST_TREE"]) / "contract/cli/src/grants/literals.rs", work / "reference.rs")
for name in ("adapter/reader_link.rs", "bench.rs", "readers.tsv"):
    shutil.copy(root / "oracle" / name, work)
(work / "reader.rs").write_text("use crate::cli_k;\n" + (root / "oracle/adapter/literals.rs").read_text())
os.chdir(work)
laser = os.environ["LASER"]
for cmd in ([laser, "--version"], ["rustc", "--version"], ["uptime"]):
    subprocess.run(cmd, check=True)
args = ["rustc", "--edition=2024", "-O", "-Adead_code", "bench.rs", "-Lnative=."]
for name in ("literals", "keys", "escape"):
    subprocess.run([laser, "build", name+".lsrk", "--symbol-prefix", "cli_grants_",
                    "--release", "--lean", "--emit-abi", "abi", "--static-lib", "lib"+name+".a"], check=True)
    args.append("-lstatic=" + name)
for variant in (["--cfg", "heap"], []):
    subprocess.run(args + variant, check=True)
    subprocess.run(["./bench"], check=True)
