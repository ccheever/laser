"""Differential probe of the adapter's Content arm on release wasm32."""
import json
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
target = 'wasm32-unknown-unknown'
libs = subprocess.check_output(['rustc', '--print', 'target-libdir', '--target', target], text=True)
if not list(Path(libs.strip()).glob('libstd-*.rlib')):
    print('Content wasm32 probe skipped (Rust target unavailable)')
    sys.exit()

game = Path(os.environ['RUST_TREE']) / 'game'
report = subprocess.check_output(['cargo', 'build', '--offline', '--locked', '--release',
                                  '--target', target, '-p', 'exact-game-core', '--message-format=json'],
                                 cwd=game, text=True)
rows = [json.loads(row) for row in report.splitlines() if row.startswith('{')]
deps = {str(Path(f).parent) for row in rows for f in row.get('filenames', [])}
core, = [f for row in rows if row.get('target', {}).get('name') == 'exact_game_core'
         for f in row['filenames'] if f.endswith('.rlib')]
types = (out / 'integrated/game/core/src/sim/types.rs').read_text()
arm = types.split('Self::Content(e) => ', 1)[1].split(',\n            Self::PressLimit', 1)[0]
render = types[types.index('fn render('):]
probe = '''
use exact_game_core::{Refused, data::refusal::Fragment};
use std::fmt;
#[allow(dead_code, unused_imports)]
mod history { include!(env!("HISTORY_ABI")); }
struct Adapter(Fragment);
impl fmt::Display for Adapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = &self.0;
        ARM
    }
}
#[no_mangle]
pub fn identical() -> bool {
    let e = Fragment::delivery("E0494", vec![]);
    let expected = Refused::Content(e.clone()).to_string();
    expected == "E0494" && Adapter(e).to_string() == expected
}
'''.replace('ARM', arm)
(out / 'content.rs').write_text(probe + render)
subprocess.run(['rustc', '--edition=2021', '--crate-type=cdylib', '--target', target, '-O', '-C', 'link-arg=--import-undefined',
                '--extern', 'exact_game_core=' + core, *['-Ldependency=' + d for d in sorted(deps)],
                'content.rs', '-o', 'content.wasm'], cwd=out, check=True,
               env=dict(os.environ, HISTORY_ABI=str(out / 'abi/history.rs')))
subprocess.run(['node', Path(__file__).with_suffix('.mjs')], cwd=out, check=True)
