from pathlib import Path
from subprocess import run
import os
from join import joined
source=joined()
tests=Path("tests.in").read_text().replace("pub fn test_lo_receipts_", "@export_abi\npub fn test_lo_receipts_")
Path("trial.lsrk").write_text(source+tests)
run([os.environ["LASER"],"build","trial.lsrk","--dev","--lean","--target=wasm32","-o","trial.wasm"],check=True)
run(["node","mutant.js",str(tests.count("@export_abi"))],check=True)
