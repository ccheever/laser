"""Run the URL witness in an isolated copy of the stock Rust crate."""
from pathlib import Path
import os,shutil,subprocess
root=Path(os.environ["RUST_TREE"]).resolve()
dst=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"ibx-url-reference"
if dst.exists(): shutil.rmtree(dst)
shutil.copytree(root,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
with (dst/"js/ibex/src/capsec_carriers.rs").open("a") as f:
    print(Path("repro/origins.rs").read_text(),file=f)
result=subprocess.check_output(["cargo","test","--config","profile.test.package.exact-js-ibex.opt-level=1","--offline","--locked","-p","exact-js-ibex","--all-features","--lib","ibx_origin_reference"],cwd=dst,text=True)
print(result)
assert "1 passed; 0 failed" in result
