use crate::{Fault,hex,gltf::model_fault,gltf_motion::no,gltf_accessor::Accessor,gltf_json::{self,Json}};
use exact_game_asset::{skeleton::Matrix,animation::Joint,model::NONE};
type Result<T>=std::result::Result<T,Fault>;
struct Parent{parent:u32}
fn words(v:&[u32])->String{hex(&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>())}

pub fn harvest(){
    for body in ["[]","[{}]",r#"[{"joints":[]}]"#,r#"[{"joints":[0]}]"#,r#"[{"joints":[2,0,1]}]"#,
        r#"[{"joints":[2,1]},{"joints":[1,0]}]"#,r#"[{"joints":[0,0]}]"#,r#"[{"joints":[0,999]}]"#,
        r#"[{"joints":[0,-1]}]"#,r#"[{"joints":[2,0],"inverseBindMatrices":0}]"#,
        r#"[{"joints":[0]},{"joints":[0],"inverseBindMatrices":0}]"#]{
        for tweak in [0u32,1,2,3]{
            if tweak!=0 && !body.contains("inverseBind"){continue}
            let raw=format!(r#"{{"skins":{body},"accessors":[{{"type":"MAT4","count":2,"componentType":5126,"bufferView":0}}],"bufferViews":[{{"buffer":0,"byteLength":128}}]}}"#);
            let mut data=[0.0f32;32];
            for i in [0,5,10,15,16,21,26,31]{data[i]=1.;}
            data[12]=3.;
            data[17]=1.;
            if tweak==1{data[7]=1.;}
            if tweak==2{data[8]=f32::NAN;}
            if tweak==3{data[15]=0.;}
            let bin=data.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
            let json=gltf_json::parse(raw.as_bytes()).unwrap();
            let (code,output)=match build(&json,&bin){
                Ok(w)=>(0,w),
                Err(e)=>{
                    let c=match e.id {
                        "A-model-skin"=>1,"A-model-joint-limit"=>2,"A-model"=>3,
                        "A-model-joint" if e.message.contains("outside")=>5,"A-model-joint"=>6,
                        "A-model-bind" if e.message.contains("affine")=>7,
                        "A-model-bind" if e.message.contains("non-finite")=>267,
                        _=>panic!("{} {}",e.id,e.message),
                    };
                    (c,vec![])
                }
            };
            println!("palette {code} {} {} {}",hex(raw.as_bytes()),hex(&bin),words(&output));
        }
    }
}

fn build(json:&Json,bin:&[u8])->Result<Vec<u32>>{
    let sources=[0usize,1,2];
    let rig=[Parent{parent:NONE},Parent{parent:0},Parent{parent:1}];
