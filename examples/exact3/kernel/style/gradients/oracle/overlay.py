from pathlib import Path
here=Path(__file__).parent
def apply(dest):
    root=dest/"kernel/style/src"
    p=root/'gradient.rs'
    s=p.read_text()
    def cut(a,b):
        nonlocal s
        i=s.index(a)
        s=s[:i]+s[s.index(b,i):]
    def method(a):
        nonlocal s
        i=s.index(a)
        s=s[:i]+s[s.index('\n    }',i)+6:]
    for a in ('impl Direction {','impl Length {'):
        i=s.index(a)
        s=s[:i]+s[s.index('\n}',i)+2:]
    method('    pub fn check(')
    method('    pub fn check_mask(')
    cut('pub fn refused_function(', 'impl Gradient {')
    method('    pub fn geometry(')
    cut('pub fn premultiplied_ramp(', 'pub const REFUSED:')
    cut('fn square(', 'fn hex(')
    cut('/// The byte index of the', '#[cfg(test)]\nmod tests;')
    # Delete comments stranded before a closing brace or the next declaration.
    import re
    s=re.sub(r'(?m)(?:^    ///[^\n]*\n)+\s*(?=\n\})','',s)
    p.write_text(s+'\n'+'\n'.join((here/name).read_text() for name in ('reference.inc','parse.rs','methods.rs')))
    marker='let tag = match color {'
    assert p.read_text().count(marker)==1
    p.write_text(p.read_text().replace(marker,"if req[0]!=0{crate::style::ks_observe(std::str::from_utf8(&text[..req[0]as usize]).unwrap(),color);}"+marker))
    (root/'gradient/placed.rs').write_text((here/'placed.rs').read_text())
