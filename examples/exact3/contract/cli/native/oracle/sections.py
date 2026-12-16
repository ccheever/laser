"""Compile the pure Rust expressions from the pinned files at rustc -O."""
from group_runner import repo, rust, work, run
import statistics

def measure(build,link):
    from stage import writers
    writers(repo,work)
    for name in ('words','slot','packages','source'): build(name)
    root=rust/'contract/cli/src'
    native=(root/'native.rs').read_text()
    packages=(root/'native/packages.rs').read_text()
    dataset=(rust/'contract/lower/src/dataset.rs').read_text()
    text=(repo/'oracle/sections.rs').read_text()
    dataset=dataset[dataset.index('const HOST_WORDS:'):dataset.index('/// A `data-` attribute')]
    definitions=native[native.index('pub const HATCH_PLATFORMS'):native.index("/// The plan's `hatches`")]
    definitions+=native[native.index('type HatchRow'):native.index('/// Every module tag')]
    text=text.replace('// DATASET',dataset).replace('// PROJECTION',definitions)
    emit=packages[packages.index('    let mut text = String::from('):packages.index('    Ok(text)')]
    # Exclude only Cargo's watch side effect, outside the pure writer.
    emit=emit[:emit.index('        if let Some(dir)')]+emit[emit.index('        text +='):]
    text=text.replace('// RENDER',emit.replace('for b in &bound','for b in bound'))
    (work/'sections.rs').write_text(text)
    link('sections',['slot','words','packages','source'])
    rows=run(2,'sections',['./sections'])
    print(rows)
    for name in ['class','module','source','manifest']:
        samples=[list(map(int,s.split()[1:])) for s in rows.splitlines() if s.startswith(name+' ')]
        assert len(samples)==15
        for j in (1,2): print(name,j,statistics.quantiles([r[j]/r[0] for r in samples],n=4))
