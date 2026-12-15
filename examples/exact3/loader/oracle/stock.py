from pathlib import Path
import os, shutil, subprocess
from tree import overlay, stub
r,w=overlay("stock")
e=w/"loader"/"examples"
e.mkdir(exist_ok=True)
stub(e)
(e/"scenarios.rs").write_text(Path("oracle/scenarios.rs").read_text().replace('"stub.rs"','"helpers/stub.rs"'))
# Stock vectors use the unmodified public Plan methods.
projection=Path("oracle/adapter/projection.rs").read_text().split("use crate::provider_k")[0]
(e/"helpers/projection.rs").write_text(projection.replace("pages(plan, r)","plan.route_static_pages(r)").replace("resources(plan, g)","plan.route_guard_resources(g)"))
subprocess.run(["cargo","run","--offline","--locked","-j","1","-p","exact-loader","--example","scenarios"],cwd=w,check=True)
