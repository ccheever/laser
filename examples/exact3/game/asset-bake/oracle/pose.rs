use crate::{hex,gltf_json::{self,Json}};
use exact_game_asset::skeleton::Matrix;
use exact_game_core::math::{Pose,Quat,Vec3};

pub fn harvest(){
    for item in ["{}",r#"{"translation":[1,2,-3],"rotation":[0,0,0.707,0.707],"scale":[3,-2,1]}"#,
          r#"{"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,1,2,3,1]}"#,
          r#"{"matrix":[-1,0,0,0,0,2,0,0,0,0,3,0,1,2,3,1]}"#,
          r#"{"matrix":[1,0,0,0,0,0,0,0,0,0,1,0,1,2,3,1]}"#,
          r#"{"matrix":[0,1,0,0,-1,0,0,0,0,0,1,0,1,2,3,1]}"#,
          r#"{"matrix":[1,0,0,0,0.1,1,0,0,0,0,1,0,1,2,3,1]}"#]{
        let json=gltf_json::parse(item.as_bytes()).unwrap();
        let matrix=json.get("matrix").floats([0.;16]).unwrap();
        let (code,output)=match rest(&json,matrix){
            Ok(p)=>{
                let a=p.translation;let q=p.rotation;let s=p.scale;
                (0,[a.x,a.y,a.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>())
            }
            Err("export a singular matrix as TRS")=>(1,vec![]),
            Err("node matrix has shear; export a TRS hierarchy")=>(2,vec![]),
            Err(e)=>panic!("{e}"),
        };
        let node=if item=="{}"{r#"{"name":"hip"}"#.into()}else{item.replacen('{',r#"{"name":"hip","#,1)};
        let src=format!(r#"{{"nodes":[{node}]}}"#);
        println!("rig {code} {} {}",hex(src.as_bytes()),hex(&output));
        println!("pose {code} {} {}",hex(item.as_bytes()),hex(&output));
    }
}
