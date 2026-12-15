"""Install an additional private test in scratch without altering any Rust body."""
from pathlib import Path
import os
import shutil
import subprocess

home = Path(__file__).resolve().parents[1]
here = Path.cwd()
root = here / 'stock'
game = root / 'game'
env = os.environ.copy()
env.update(READ_BOUNDARY=str(here / 'boundary.txt'), READ_LOG=str(here / 'trace.txt'), CARGO_PROFILE_DEV_DEBUG='0',
           CARGO_TARGET_DIR=str(here / 'stock-target'), RUST_TEST_THREADS='2')
shutil.copytree(env['RUST_TREE'], root, symlinks=True)
with (game / 'core/src/tests/read_routes.rs').open('a') as f:
    for name in ['boundary.rs', 'trace.rs']:
        f.write('\n' + (home / 'oracle' / name).read_text())
with (here / 'stock-wasm.log').open('w') as stream:
    subprocess.run(['cargo', 'check', '--offline', '--locked', '--release', '--target',
                    'wasm32-unknown-unknown', '-p', 'exact-game-core'], cwd=game, env=env,
                   stdout=stream, stderr=subprocess.STDOUT, check=True)
for target, filters in [(['--lib'], ['read::']), (['--test', 'suite'], ['before::', 'marks::', 'present_reads::'])]:
    with open(here / ('stock-' + target[-1].lstrip('-') + '.log'), 'w') as stream:
        subprocess.run(['cargo', 'test', '--offline', '--locked', '-p', 'exact-game-core', *target,
                        '--', '--nocapture', '--test-threads=1', *filters], cwd=game,
                       env=env, stdout=stream, stderr=subprocess.STDOUT, check=True)
