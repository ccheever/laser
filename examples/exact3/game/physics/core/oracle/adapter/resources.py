from .settings import replace
from pathlib import Path
def overlay(src):
    p=src/'profile.rs'
    code=p.read_text()
    shim=(Path(__file__).parent/'profile.rs').read_text()
    p.write_text(code[:code.index('    use std')]+shim+code[code.index('\n}',code.index('    use std')):])
    p=src/'registration.rs'
    code=p.read_text()
    code=replace(code,'pub fn rolling_list(','''let mut cmd=[0];
        assert_eq!(crate::ffi::pc_register(3,&mut cmd).unwrap(),1);
        match cmd[0]{4=>r.list(rolling::list()),_=>unreachable!()}''')
    code=code[:code.index('fn common(')]+'''
fn execute(mut r:Registration,group:u32,make:Make,boundary:Boundary)->Registration{
    let mut steps=[0;6];
    let n=crate::ffi::pc_register(group,&mut steps).unwrap();
    assert_eq!(n,6);
    for op in steps{
        r=match op{
            1=>r.list(shared::list()),
            2=>r.capability_with_boundary(Some(planar::list()),make,boundary),
            3=>r.capability_with_boundary(Some(spatial::list()),make,boundary),
            35=>r.paged::<TouchingSet>(),
            36=>r.paged::<BaselineTouchingSet>(),
            37=>r.paged::<ManifoldMetas2D>(),
            38=>r.paged::<ManifoldImpulses2D>(),
            39=>r.paged::<ManifoldMetas3D>(),
            40=>r.paged::<ManifoldImpulses3D>(),
            _=>unreachable!(),
        }
    }
    r
}
pub fn register_2d(r:Registration,make:Make,boundary:Boundary)->Registration{execute(r,1,make,boundary)}
pub fn register_3d(r:Registration,make:Make,boundary:Boundary)->Registration{execute(r,2,make,boundary)}
'''
    p.write_text(code)
    p=src/'boundary.rs'
    code=replace(p.read_text(),'pub fn cold_keys_in(', 'pc_cold(state,quota,find_low,candidate,seek,out)')
    code=code.replace('i > pair.low.index && i <= end && keep(i)','crate::ffi::pc_cold_keep(i,pair.low.index,end).unwrap() && keep(i)')
    code=code.replace('self.ids.partition_point(|&i| i < pair.high.index)','crate::ffi::pc_cold_seek(&self.ids,pair.high.index).unwrap() as usize')
    p.write_text(code+(Path(__file__).parent/'cold.rs').read_text())
    p=src/'state.rs'
    code=p.read_text().replace('if state.pending == 0 {','let action=crate::ffi::pc_observation(state.pending!=0,next.is_some()).unwrap();if action==0 {').replace('if let Some(cursor) = next {','if action==1 {let cursor=next.unwrap();')
    p.write_text(code)
