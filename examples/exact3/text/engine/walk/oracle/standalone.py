"""Build the walk library from the published K modules alone."""
import os
import subprocess
from assemble import here, link_contracts, scratch
from groups import fragment, members
import stage

assert "RUST_TREE" not in os.environ
paths = [here / p for p in stage.support] + members("walk")
source = "\n".join(fragment(path) for path in paths) + "\n"
(scratch / "engine.lsrk").write_text(link_contracts(source))
for target, output in (("native64", ["--emit-abi", "native"]), ("wasm32", ["-o", "engine.wasm"])):
    subprocess.run([os.environ["LASER"], "build", "engine.lsrk", "--release", "--lean",
                    "--target=" + target, *output], cwd=scratch, check=True)
    print("Built", target, "without RUST_TREE")

import owner
def invoke(*args):
    return subprocess.check_output(args, cwd=scratch, text=True)
print("Native storage owner",owner.build(invoke,stage.support))
