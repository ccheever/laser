use crate::{Fault,gltf_json::{self,Json},gltf_motion::no,gltf::model_fault,gltf_accessor::Accessor,hex};
type Result<T>=std::result::Result<T,Fault>;

fn motion(src:&str){
    let json=gltf_json::parse(src.as_bytes()).unwrap();
    let (code,place)=match preflight(&json){
        Ok(())=>(0,""),
        Err(ref e)=>{
            let code=match e.id{
                "A-model"=>1,
                "A-model-influences"=>4,
                "A-model-morph" if e.message.starts_with("nodes")=>5,
                "A-model-morph" if e.message.contains("primitives")=>3,
                "A-model-morph"=>2,
                _=>panic!("{} {}",e.id,e.message),
            };
            let place=if code==1{String::new()}else{e.message.split_once(':').unwrap().0.to_string()};
            println!("motion {code} {} {}",hex(src.as_bytes()),hex(place.as_bytes()));
            return;
        }
    };
    println!("motion {code} {} {}",hex(src.as_bytes()),hex(place.as_bytes()));
}

pub fn harvest(){
    for src in [r#"{"meshes":[],"nodes":[]}"#,r#"{}"#,r#"{"meshes":[{}]}"#,r#"{"meshes":[]}"#,
        r#"{"meshes":[{"primitives":[]},{"weights":[]}]}"#,
        r#"{"meshes":[{"primitives":[]},{"primitives":[{},{"targets":[]}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"JOINTS_0":0,"WEIGHTS_0":1}}]}],"nodes":[{},{}]}"#,
        r#"{"meshes":[{"primitives":[{},{"attributes":{"JOINTS_1":0}}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"WEIGHTS_":0}}]}]}"#,
        r#"{"meshes":[{"primitives":[{"attributes":{"WEIGHTS_00":0}}]}]}"#,
        r#"{"meshes":[],"nodes":[{},{},{"weights":[1]}]}"#]{motion(src);}
    for (values,hz,cubic) in [
        (vec![0.,0.1,0.25],60,false),(vec![0.,1.0625],8,false),(vec![0.,1.01],60,true),
        (vec![0.],60,false),(vec![0.],60,true),(vec![0.,1.],0,false),
        (vec![0.,65535.],1,true),(vec![0.,65536.],1,true),(vec![-1.,0.],60,false),
        (vec![0.,0.001],60,false),(vec![1.,0.5],60,true),(vec![0.,f32::NAN],60,true),
        (vec![f32::INFINITY],60,false),(vec![0.001],1,false),(vec![0.,1.,1.],16,false)
    ]{
        let input=values.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>();
        let interpolation=if cubic{"CUBICSPLINE"}else{"LINEAR"};
        let template=format!(r#"{{"accessors":[{{"componentType":5126,"count":{},"type":"SCALAR","bufferView":0}}],"bufferViews":[{{"buffer":0,"byteLength":{}}}],"sampler":{{"input":0,"interpolation":"{interpolation}"}}}}"#,values.len(),input.len());
        let root=gltf_json::parse(template.as_bytes()).unwrap();
        let mut expected=vec![];
        let (code,index)=match times(&root,&input,root.get("sampler"),hz,"sampler"){
            Ok((ticks,len))=>{expected.push(len);expected.extend(ticks);(0,0)},
            Err(e)=>{
                let code=match e.id{
                    "A-model-key-order"=>5,
                    "A-model-cubic-count"=>2,
                    "A-model-keys" if e.message.contains("non-finite attribute")=>67,
                    "A-model-keys" if e.message.contains("time is not finite")=>4,
                    _=>panic!("{} {}",e.id,e.message),
                };
                let index=e.message.split(".keys[").nth(1).map(|s|s.split(']').next().unwrap().parse::<u32>().unwrap()).unwrap_or(0);
                (code,index)
            }
        };
        println!("keytime {hz} {cubic} {code} {index} {} {} {}",hex(template.as_bytes()),hex(&input),
            hex(&expected.iter().flat_map(|t|t.to_le_bytes()).collect::<Vec<_>>()));
    }
}
