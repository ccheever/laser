from pathlib import Path
import os, shutil, subprocess
from tree import overlay
r,w=overlay("stock")
e=w/"loader"/"examples"
e.mkdir(exist_ok=True)
(e/"helpers").mkdir(exist_ok=True)
(e/"helpers"/"stub.rs").write_text("".join((r/"loader/src/tests.rs").read_text().splitlines(True)[27:132]))
(e/"scenarios.rs").write_text(Path("oracle/scenarios.rs").read_text().replace('"stub.rs"','"helpers/stub.rs"'))
shutil.copy("oracle/adapter/projection.rs",e/"helpers")
subprocess.run(["cargo","run","--offline","--locked","-j","1","-p","exact-loader","--example","scenarios"],cwd=w,check=True)
