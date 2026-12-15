"""Compare pose break queues before the hierarchy consumes them."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
from private import rustc

out = Path(sys.argv[1]).resolve()
work = out/'break_pages'
work.mkdir()
game = Path(os.environ['RUST_TREE'])/'game'
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
src = work/'src'
shutil.copytree(game/'core/src', src)
with (src/'world.rs').open('a') as f:
    f.write('\n'+(here/'probe.rs').read_text())
shutil.copy(here/'observe.rs', work/'break_pages.rs')
flags = rustc(out)
lib = work/'libexact_game_core.rlib'
subprocess.run([*flags, '--crate-name', 'exact_game_core', '--crate-type', 'rlib',
                src/'lib.rs', '-o', lib], cwd=game, check=True)
(work/'run.rs').write_text('mod break_pages; fn main() { print!("{}", break_pages::observe()); }\n')
subprocess.run([*flags, '--extern', f'exact_game_core={lib}', work/'run.rs', '-o', work/'record'],
               cwd=game, check=True)
with (work/'observed.txt').open('w') as stream, (work/'record.log').open('w') as log:
    subprocess.run([work/'record'], stdout=stream, stderr=log, cwd=work, check=True)
