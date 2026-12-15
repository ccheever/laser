"""Log the operations executed by the original three-history proof in order."""
from pathlib import Path
import sys

p = Path(sys.argv[1])/'game/core/src/scratch.rs'
text = p.read_text()
# Sentinels declared before each shadow are dropped immediately after it.
# Both the early return and the successful loop use Rust's real scope exits.
for name, release in [('checkpoint', 'drop_opened'), ('fresh', 'drop_loaded')]:
    start = '                let mut ' + name + ' ='
    assert text.count(start) == 1
    text = text.replace(start, f'                let _{name}_release = ProofRelease("{release}");\n' + start)
for line, event in [
    ('pub fn prove_scratch(&mut self, ticks: u64) -> Result<(), ScratchMismatch> {', 'start {ticks}'),
    ('let tick = self.tick();', 'tick'),
    ('let mut checkpoint = self.checkpoint().open();', 'open'),
    ('checkpoint.world.scratch = Default::default();', 'clear_opened'),
    ('let mut fresh = self.order_copy();', 'load'),
    ('fresh.world.scratch = Default::default();', 'clear_loaded'),
    ('fresh.step(1);', 'step_loaded'),
    ('checkpoint.step(1);', 'step_opened'),
    ('self.step(1);', 'step_kept'),
    ('let used = self.world.scratch.used().join(",");', 'mismatch'),
    ('            Ok(())', 'done'),
]:
    assert text.count(line) == 1, line
    call = 'proof_log(format_args!("' + event + '"));'
    if event.startswith('tick'):
        call = 'proof_log(format_args!("tick {}", tick.0));'
    inserted = line + '\n                ' + call if event != 'done' else '            ' + call + '\n' + line
    text = text.replace(line, inserted)
expr = '(self.hash(), fresh.hash(), checkpoint.hash())'
assert text.count(expr) == 1
text = text.replace(expr, '''(proof_hash("kept", self.hash()), proof_hash("loaded", fresh.hash()),
                    proof_hash("opened", checkpoint.hash()))''')
text += '''
#[cfg(debug_assertions)]
fn proof_log(args: std::fmt::Arguments<'_>) {
    if let Some(path) = std::env::var_os("GC_PROOF_LOG") {
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
                 "{args}").unwrap();
    }
}
#[cfg(debug_assertions)]
fn proof_hash(name: &str, hash: u64) -> u64 {
    proof_log(format_args!("{name} {hash}"));
    hash
}
#[cfg(debug_assertions)]
struct ProofRelease(&'static str);
#[cfg(debug_assertions)]
impl Drop for ProofRelease {
    fn drop(&mut self) { proof_log(format_args!("{}", self.0)); }
}
'''
p.write_text(text.replace('use crate::{Sim, Tick};', 'use crate::{Sim, Tick};\n    use super::{ProofRelease, proof_log, proof_hash};'))
