"""Replace private support bodies and project private API bits only in the overlay."""
from pathlib import Path

def install(grid):
    api=grid.parent/'api/src/ratio.rs'
    with api.open('a') as out:
        out.write("""
impl AspectRatio {
    pub fn gd_support_words(self) -> [u32;2] { [self.width.to_bits(),self.height.to_bits()] }
}
""")
    p=grid/'src/simple_inline/support.rs'
    s=p.read_text()
    # Keep the exchange structs used directly by the unported frame.
    prefix=s[:s.index('/// Releases any speculatively built')]
    assert 'fn ' not in prefix
    d=Path('support/oracle/adapter')
    p.write_text(prefix+'\n'+'\n'.join((d/(f+'.rs')).read_text() for f in
        ['inputs','boxes','facts','intrinsic','holds','pool']))
    def change(name,old,new,n=1):
        file=grid/'src'/name
        text=file.read_text()
        assert text.count(old)==n,old
        file.write_text(text.replace(old,new))
    change('simple_inline.rs','guard.ids[idx].is_some()','guard.has(idx)')
    change('oof.rs','self.refs.root = Some(', 'self.refs.put_root(')
    change('lib.rs','self.refs.root.take()', 'self.refs.take_root()',2)
    change('lib.rs','self.refs.retained.is_empty()', 'self.refs.count()==0')
    change('lib.rs','self.refs.retained.pop()', 'self.refs.pop()')

def compare_adapter(run, dst, work):
    # This extra probe is built only after the unchanged grid and block
    # tests finish. Restore the adapter even when compilation fails.
    import re
    path=dst/'layout/grid/src/simple_inline/support.rs'
    original=path.read_text()
    oracle=Path('support/oracle')
    cases=(oracle/'harvest.rs').read_text().split('fn pool_cases()')[0]
    cases=cases.replace('    pool_cases();','').replace('    recording::cases();','')
    cases=cases.replace('pub(crate) fn harvest_support()', '#[test]\nfn harvest_support()')
    try:
        path.write_text(original+'\n'+cases)
        log=run('cargo','test','--offline','--locked','--target-dir',work/'integrated',
                '-p','exact-layout-grid','--lib','harvest_support','--','--nocapture','--test-threads=1',cwd=dst)
        rows=re.findall(r'([1-5]\t[0-9a-f]+)$',log,re.M)
        expected=[r for r in (oracle/'vectors.tsv').read_text().splitlines() if r[0] in '12345']
        assert rows and len(rows)==len(expected),(len(rows),len(expected),log[-450:])
        for i,(a,b) in enumerate(zip(rows,expected)):
            assert a==b,(i,a,b)
        return len(rows)
    finally:
        path.write_text(original)
