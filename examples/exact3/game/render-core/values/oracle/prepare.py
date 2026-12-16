import re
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
        s[s.index('    /// World to clip space',s.index('pub fn project_2d_pair')):])
    path=src/'looks.rs'
    constants = re.findall(r'^const RC_PLACE_(?:ID|LIST|INDEX):.*$', (here.parent/'looks.lsrk').read_text(), re.M)
    assert len(constants) == 3
    path.write_text('use exact_game_core::math::Pose;\n#[derive(Clone, Debug)] pub struct Place(pub Pose);\n'
                    + ''.join(c + ';\n' for c in constants) + (here/'adapter/looks.rs').read_text())
    path=src/'renderer.rs'
    s=path.read_text()
    check='cfg!(any(debug_assertions, exact_post_seed)) && self.faults & (1 << fault as u32) != 0'
    assert s.count(check)==1
    path.write_text(s.replace(check,'''crate::rc_native::rc_fault_active(self.faults as u64,
            (self.faults >> 64) as u64, fault as u32,cfg!(any(debug_assertions, exact_post_seed))).unwrap()'''))
    path=src/'refusal.rs'
    s=path.read_text()
    from runpy import run_path
    declarations = run_path(str(here/'original.py'))['declarations']
    wrappers = []
    for i, (name, args, _) in enumerate(declarations(src)):
        params = ', '.join(f'{k}: {v}' for k,v in args.items())
        values = ', '.join(f'{k}.into()' for k in args)
        result, call = ('Fragment','fragment') if name == 'pixel_fit' else ('!', 'raise')
        wrappers.append(f"""#[cfg_attr(exact_baked_shaders, allow(dead_code))]
pub(crate) fn {name}({params}) -> {result} {{
    static CODE: OnceLock<[u8;5]> = OnceLock::new();
    {call}({i}, &CODE, vec![{values}])
}}
""")
    path.write_text(s[:s.index('impl fmt::Display')]+(here/'adapter/refusal.rs').read_text()+''.join(wrappers))
    data=src.parents[1]/'data/src'
    lib=data/'lib.rs'
    lib.write_text(lib.read_text()+'\n'+(src/'lib.rs').read_text().splitlines()[-1]+'\n')
    path=data/'refusal.rs'
    s=path.read_text()
    path.write_text(s[:s.index('impl Refusal {')]+(here/'adapter/receipt.rs').read_text()+s[s.index('/// Raises a typed'):])
