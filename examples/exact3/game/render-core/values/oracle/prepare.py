from pathlib import Path
here=Path(__file__).resolve().parent
def install(src):
    path=src/'view.rs'
    s=path.read_text()
    def span(a,b):
        i=s.index(a)
        return s[i:s.index(b,i+1)]
    path.write_text(span('//! One view','fn round_ties_away')+
        span('#[derive(Clone, Copy','/// A lens between')+
        (here/'wire.rs').read_text()+(here/'adapter/view.rs').read_text()+
        span('impl ViewMath {','    fn build<')+
        span('    /// The view of a camera that stands','    /// The same view upside')+
        span('    /// The frame\x27s phase','    /// Where a point of the world')+
        span('    /// Projects a 2D point','    /// Projects once')+
        s[s.index('    /// World to clip space',s.index('pub fn project_2d_pair')):])
    path=src/'looks.rs'
    path.write_text(path.read_text().replace('Clone, Debug, PartialEq','Clone, Debug')+(here/'adapter/looks.rs').read_text())
    path=src/'renderer.rs'
    s=path.read_text()
    check='cfg!(any(debug_assertions, exact_post_seed)) && self.faults & (1 << fault as u32) != 0'
    assert s.count(check)==1
    path.write_text(s.replace(check,'''crate::rc_native::rc_fault_active(self.faults as u64,
            (self.faults >> 64) as u64, fault as u32,cfg!(any(debug_assertions, exact_post_seed))).unwrap()'''))
    path=src/'refusal.rs'
    s=path.read_text()
    path.write_text(s[:s.index('impl fmt::Display')]+(here/'adapter/refusal.rs').read_text()+
                    s[s.index('#[cfg(any(',s.index('fn sampled_name')):])
    data=src.parents[1]/'data/src'
    lib=data/'lib.rs'
    lib.write_text(lib.read_text()+'\n'+(src/'lib.rs').read_text().splitlines()[-1]+'\n')
    path=data/'refusal.rs'
    s=path.read_text()
    path.write_text(s[:s.index('impl Refusal {')]+(here/'adapter/receipt.rs').read_text()+s[s.index('/// Raises a typed'):])
