use super::*;
use exact_game_physics_3d::{StepError,TriMesh3D};
use std::fmt::Write;
#[test]
fn harvest() {
    let mut v=String::new();
    for (i,(nx,nz,n)) in [(0,1,0),(1,0,0),(65537,1,0),(256,256,0),(1,2,5),(3,2,12),(1,1,4),(u32::MAX,u32::MAX,0)].into_iter().enumerate(){
        let status=match TriMesh3D::heightfield([nx,nz],[0.;2],[1.;2],&vec![0.;n]){
            Ok(_)=>0, Err(StepError::Invalid(s)) if s.contains("no cells")=>1,
            Err(StepError::Invalid(s)) if s.contains("65536")=>2,
            Err(StepError::Invalid(s)) if s.contains("samples")=>3,_=>panic!()
        };
        writeln!(v,"pub fn test_hf_count{i}() -> bool:\n\treturn hf_count(nx: {nx}, nz: {nz}, samples: {n})=={status}").unwrap();
    }
    std::fs::write(std::env::var("VECTORS").unwrap(),v).unwrap();
}
