"""Re-run the same 672 refusal inputs through the linked adapter."""
import os
from pathlib import Path
import subprocess
here = Path(os.environ["here"])
out = Path(os.environ["TMPDIR"])
lib = Path(os.environ["CARGO_TARGET_DIR"]) / 'debug'
# Use the crate archive reported by Cargo, also on split build layouts.
files = subprocess.check_output(['cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json'],text=True)
import json
dirs = {str(Path(p).parent) for a in map(json.loads,files.splitlines()) for p in a.get("filenames",[])}
subprocess.run(['rustc','--edition','2021','-C','overflow-checks=yes','-Lnative='+str(out),'--extern',
                'exact_game_core='+str(lib/'libexact_game_core.rlib'), *['-Ldependency='+p for p in sorted(dirs)],
                str(here/'oracle/refusals.rs'), '-o', str(out/'probe')],check=True)
work = out/'panic-probe'
work.mkdir()
subprocess.run([out/'probe'],cwd=work,check=True)
assert (work/'refusals.bin').read_bytes() == (out/'refusals.bin').read_bytes()
print('672 Rust panic and precedence cases matched the K adapter')
