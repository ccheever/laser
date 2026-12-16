"""Optional high-memory differential for an absolute byte offset above u32."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

build = Path(sys.argv[1]).resolve()
src = Path(os.environ["RUST_TREE"]).resolve() / "game/scene-text/src"
lib = (src / "lib.rs").read_text()
body = lib[lib.index("pub const VALUE_NESTING"):lib.index("/// What a check gives")]
body += lib[lib.index("/// A behaviour broken"):lib.index('/// Checks `files`')]
oracle = Path(__file__).resolve().parents[1]
header = f'''use std::fmt;
{body}
#[path={json.dumps(str(src / "lex.rs"),ensure_ascii=False)}] mod lex;
#[path={json.dumps(str(oracle / "lex_limits.rs"),ensure_ascii=False)}] mod lex_limits;
mod k {{include!(env!("ST_ABI"));}}
'''
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as directory:
    path = Path(directory)
    (path / "wide.rs").write_text(header + Path(__file__).with_suffix(".rs").read_text())
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", "-O", "-Cdebug-assertions=yes",
                    "-Coverflow-checks=yes", "wide.rs", "-Lnative=" + str(build),
                    "-lstatic=st", "-o", "wide"], check=True, cwd=path,
                   env=dict(os.environ, ST_ABI=str(build / "abi/st.rs")))
    subprocess.run(["./wide"], check=True, cwd=path)
