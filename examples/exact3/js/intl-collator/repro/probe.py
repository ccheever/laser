"""Exploratory full-data comparison, independent of check.sh's seeded corpus."""
from pathlib import Path
import sys, os, shutil, subprocess
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "k-intl-collator"
src = work / "ref/js/intl-pack"
os.environ.update(CARGO_PROFILE_RELEASE_LTO="false",CARGO_TARGET_DIR=str(work/"cargo"), TMPDIR=str(work),
                  K_LIB=str(work), K_ABI=str(work/"jc.rs"))
name = sys.argv[1] if len(sys.argv)>1 else "probe"
shutil.copyfile(f"repro/{name}.rs", src/f"examples/{name}.rs")
subprocess.run(["cargo","rustc","--offline","--locked","--release","--example",name,
                "--","-L",work,"-l","static=jc"],cwd=src,check=True)
subprocess.run([work/"cargo/release/examples"/name],cwd=src,check=True)
