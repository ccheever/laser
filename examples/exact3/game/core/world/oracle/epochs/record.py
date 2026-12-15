"""Call the original private epoch method at values a normal run cannot reach."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
from private import rustc

out = Path(sys.argv[1]).resolve()
work = out/'epochs'
work.mkdir()
game = Path(os.environ['RUST_TREE'])/'game'
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
src = work/'src'
shutil.copytree(game/'core/src', src)
with (src/'scratch.rs').open('a') as f:
    f.write('\n'+(here/'observe.rs').read_text())
with (src/'lib.rs').open('a') as f:
    f.write('\npub use scratch::observe_epoch;\n')
flags = rustc(out)
lib = work/'libexact_game_core.rlib'
subprocess.run([*flags, '--crate-name', 'exact_game_core', '--crate-type', 'rlib',
                src/'lib.rs', '-o', lib], cwd=game, check=True)
(work/'run.rs').write_text('fn main() { print!("{}", exact_game_core::observe_epoch()); }\n')
subprocess.run([*flags, '--extern', f'exact_game_core={lib}', work/'run.rs', '-o', work/'record'],
               cwd=game, check=True)
with (work/'observed.txt').open('w') as stream, (work/'record.log').open('w') as log:
    subprocess.run([work/'record'], stdout=stream, stderr=log, cwd=work, check=True)
