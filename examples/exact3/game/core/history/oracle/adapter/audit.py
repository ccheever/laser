"""Check real calls, oracle results and every generated early-return mutant."""
import json
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
game = out / 'integrated/game'
entries = (out / 'entries').read_text().splitlines()
from entries import ENTRIES, check_installation
check_installation(game / 'core/src')
assert entries == ENTRIES, entries
example = out / 'history_probe.rs'
example.write_text('''
#[allow(unused_imports, dead_code)]
#[path = "poison.rs"]
mod poison;
fn main() {
    let skip = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    exact_game_core::history_audit_begin(skip);
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(poison::adapter_scenario);
    eprintln!("{}", exact_game_core::history_audit_seen());
    result.unwrap();
}
''')
build = subprocess.run(['cargo', 'build', '--offline', '--locked', '-p',
                                  'exact-game-core',
                                  '--message-format=json'], cwd=game, text=True, stdout=subprocess.PIPE)
report = build.stdout
rows = [json.loads(row) for row in report.splitlines() if row.startswith('{')]
for row in rows:
    if row.get('reason') == 'compiler-message':
        print(row['message']['rendered'], file=sys.stderr)
build.check_returncode()
binary = out / 'history_probe'
deps = {str(Path(f).parent) for row in rows for f in row.get('filenames', [])}
core, = [f for row in rows if row.get('target', {}).get('name') == 'exact_game_core'
         for f in row.get('filenames', []) if f.endswith('.rlib')]
subprocess.run(['rustc', '--edition=2021', '--extern', 'exact_game_core=' + core,
                *['-Ldependency=' + d for d in sorted(deps)], '-Lnative=' + str(out),
                example, '-o', binary], check=True, cwd=out,
               env=dict(os.environ, CARGO_PKG_NAME='exact-game-core'))
want = (out / 'scenario.txt').read_text()
mask = (1 << len(entries)) - 1


def trial(skip):
    p = subprocess.run([binary, str(skip)], capture_output=True, text=True, timeout=60)
    hits = int(p.stderr.strip())
    return not p.returncode and p.stdout == want, hits, p.stdout


ok, hits, actual = trial(len(entries))
assert ok and hits == mask, (want, actual, [name for i, name in enumerate(entries) if not hits & (1 << i)])
for i, entry in enumerate(entries):
    ok, hits, actual = trial(i)
    assert not ok and not hits & (1 << i), entry
    print('Rejected native bypass', entry)
