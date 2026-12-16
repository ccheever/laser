from pathlib import Path
import os
import subprocess

work = Path(os.environ["TMPDIR"])
src = (Path(os.environ["RUST_TREE"])/"gpu/metal/src/resources.rs").read_text()
body = src[src.index("#[derive(Default)]"):src.index("pub(super) type Map")]
(work/"bench.rs").write_text(body.replace("pub(super) ","") + Path("oracle/bench.rs").read_text())
exe = work/"bench"
subprocess.run(["rustc","--edition=2024","-O",work/"bench.rs","-L",work,
                "-lstatic=candidate","-o",exe],check=True)
subprocess.run([exe],check=True)
