"""Each variant has a private workspace, build script and Cargo target."""
import os
import shutil
from pathlib import Path

rust = Path(os.environ["RUST_TREE"]).resolve()
work = Path(os.environ["TMPDIR"]).resolve()
crate = Path("engine/core-plan")
src = crate / "src"

def tree(mode):
    dest = work / mode
    if not (dest / "Cargo.lock").is_file():
        shutil.copytree(rust, dest, symlinks=True,
                        ignore=shutil.ignore_patterns("target", ".git", "node_modules"))
    return dest

def write(path, text):
    if not path.exists() or path.read_text() != text:
        path.write_text(text)

def oracle():
    dest = tree("reference")
    door = (rust/src/"state/door_tests.rs").read_text()
    case = door.split("fn an_unopened_continuation_keeps_its_place_for_retry()")[1]
    source = case.split("contract::compile(")[1].split(",\n    ).unwrap()")[0].strip()
    helper = door[door.index("fn boot("):].split("\n}")[0]+"\n}"
    extra = Path("oracle/harvest.rs").read_text()
    write(dest/src/"state.rs", (rust/src/"state.rs").read_text()+
          '\n#[cfg(test)] mod data_oracle {\n'+helper+'\nconst QUEUE:&str='+source+';\n'+extra+'\n}\n')
    projection = Path("oracle/adapter/terminal.rs").read_text().split("pub fn types_compatible")[0]
    for name, code in [("terminal_reload","use exact_plan::TypesId;\n"+projection+Path("oracle/types.rs").read_text()),
                       ("guards",Path("oracle/guard.rs").read_text()),
                       ("landed_tests",Path("oracle/landing.rs").read_text())]:
        path=src/"state"/(name+".rs")
        write(dest/path,(rust/path).read_text()+'\n#[cfg(test)] mod vectors { use super::*; use alloc::collections::BTreeMap;\n'+code+'\n}\n')
    return dest

if __name__ == "__main__":
    oracle()
