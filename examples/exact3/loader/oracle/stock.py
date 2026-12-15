from pathlib import Path
import os, shutil, subprocess
d, rust = Path(os.environ["TMPDIR"]), Path(os.environ["RUST_TREE"])
r,w=rust,d/"stock"
w.mkdir(exist_ok=True)
for path in r.iterdir():
    dest=w/path.name
    if not dest.exists():
        if path.name=="loader":shutil.copytree(path,dest)
        elif path.is_file():shutil.copy(path,dest)
        else:dest.symlink_to(path)
shutil.copytree(r/"loader",w/"loader",dirs_exist_ok=True)
e=w/"loader"/"examples"
e.mkdir(exist_ok=True)
(e/"helpers").mkdir(exist_ok=True)
(e/"helpers"/"stub.rs").write_text("".join((r/"loader/src/tests.rs").read_text().splitlines(True)[27:132]))
(e/"scenarios.rs").write_text(Path("oracle/scenarios.rs").read_text().replace('"stub.rs"','"helpers/stub.rs"'))
shutil.copy("oracle/adapter/projection.rs",e/"helpers")
subprocess.run(["cargo","run","--offline","--locked","-p","exact-loader","--example","scenarios"],cwd=w,check=True)
