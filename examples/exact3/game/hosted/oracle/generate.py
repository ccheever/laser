"""Compare private Rust parsers and native K, separate from the integration copy."""
import shutil
from pathlib import Path
from integrate import prepare


def generate(work, workspace, run):
    game = workspace('grammar')
    src = game/'hosted/src'
    example = game/'hosted/examples/grammar'
    # Compile a verbatim second copy of the original crate root as an example.
    # Appended probes see the private Rust functions in their original modules.
    shutil.copytree(src, example)
    (example/'lib.rs').rename(example/'main.rs')
    with (example/'main.rs').open('a') as f:
        f.write('\n' + Path('oracle/grammar.rs').read_text())
    with (example/'publications.rs').open('a') as f:
        f.write('\n' + Path('oracle/grammar_fields.rs').read_text())
    prepare(game, work)
    lib = src/'lib.rs'
    lib.write_text(lib.read_text().replace('mod k;', 'pub mod k;', 1) +
                   '\npub use publications::audit_schema;\n')
    with (src/'publications.rs').open('a') as f:
        f.write('''
pub fn audit_schema(shape:&Shape) -> (Vec<u32>, Vec<u8>) {
    let mut schema = Schema::default();
    schema.pack("", shape).unwrap();
    (schema.words, schema.names)
}
''')
    with (src/'envelope.rs').open('a') as f:
        f.write('''
impl HostedWorld {
    pub fn audit_sequence(&mut self,n:u64) { self.w[CUSTOM]=n; }
    pub fn audit_load(&mut self, bytes:&[u8], now:WallTime)
        -> Result<(Origin,bool,Option<u64>),Refusal> {
        self.load(bytes,now)?;
        Ok((self.post_origin(), self.w[FOCUS]!=0, (self.w[RETURN]!=0).then_some(self.w[DURATION])))
    }
}
''')
    args = ['cargo', 'run', '--offline', '--locked', '--release', '--quiet',
            '-p', 'exact-game-hosted', '--example', 'grammar']
    out = run(*args, cwd=game, log='grammar.log')
    print(out, flush=True)
    stats = {}
    for line in out.splitlines():
        entry, seed, equal, declined = line.split()
        stats[entry] = dict(seed=seed, compared=int(equal), refused=int(declined))
    parsers = {'snapshot', 'plain', 'envelope', 'origin', 'unhex', 'pin'}
    assert set(stats) == parsers | {'refusals', 'overflow', 'audit_edges', 'reverse_fields', 'trim_scalars'}
    assert all(stats[k]['compared'] >= 1_000_000 for k in parsers)
    assert stats['trim_scalars']['compared'] == 0x110000 - 0x800
    assert stats['audit_edges']['refused'] and stats['reverse_fields']['compared'] >= 6000
    assert stats['refusals']['refused'] and stats['overflow']['refused']
    return dict(command=' '.join(args), generated=stats)
