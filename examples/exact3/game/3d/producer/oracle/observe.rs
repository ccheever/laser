include!("diagnostics.rs");
fn main(){
    config();
    let mut ids=exact_game_3d::RESERVED_PARTS.to_vec();
    ids.push(exact_game_3d::MODEL_PARTS);
    std::fs::write("parts.bin",ids.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>()).unwrap();
    cores();
    integrals();
    let mut buf=vec![];
    let entries=entries();
    for i in 0u32..48{
        let mut src=format!("// {i}\n");
        for &(tag,from,_) in &entries{
            if tag as u32==i{src.push_str(from);src.push('\n');}
        }
        let mut out=src.repeat(2);
        let input=out.clone();
        apply_shader_faults(1u64<<i,&mut out);
        for text in [input,out]{
            buf.extend((text.len() as u32).to_le_bytes());
            buf.extend(text.as_bytes());
        }
    }
    std::fs::write("shaders.bin",buf).unwrap();
}
fn config(){
    use exact_game_3d::{Solids,Shadows,ShadowQuality,Shape,Vertex};
    use exact_game_core::math::{powf,Vec3};
    std::panic::set_hook(Box::new(|_|{}));
    let mut buf=vec![];
    for i in 0..96usize{
        let n=[0,1,2,3,4,3][i%6];
        let size=[15,16,17,18,19,1024,4096,16][i/6%8];
        let distance=if i%13==1{f32::INFINITY}else if i%11==3{0.0}else{100.};
        let quality=i>=48;
        let radius=[0.49,0.5,2.5,5.75,6.,6.1,f32::NAN,4.0][(i+i/8)%8];
        let s=Shadows::new().cascades(n).size(size).distance(distance).quality(if quality{ShadowQuality::High}else{ShadowQuality::Standard}).filter_radius(radius);
        let valid=std::panic::catch_unwind(||Solids::new().shadows(s)).is_ok();
        for w in [n,size,distance.to_bits(),quality as u32,radius.to_bits(),if valid{1+quality as u32}else{0}] {buf.extend(w.to_le_bytes());}
    }
    std::fs::write("shadow.bin",buf).unwrap();
    let mut buf=vec![];
    for v in [0.,-0.,-4.,-4.0001,-3.9999,0.01,-0.01,-1.,-1.5,-2.,-2.75,-3.25,1.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN]{
        let valid=std::panic::catch_unwind(||Solids::new().mip_lod_bias(v)).is_ok();
        for w in [v.to_bits(),valid as u32,if valid{powf(2.,v).to_bits()}else{0}]{buf.extend(w.to_le_bytes());}
    }
    std::fs::write("mip.bin",buf).unwrap();
    let mut buf=vec![];
    for i in 0..20usize{
        let n=[0.,0.998,0.999,1.,1.001,1.002,-1.,f32::INFINITY,f32::NAN,1.][i%10];
        let x=if i==9{f32::NAN}else{4.};
        let count=if (10..13).contains(&i){i-10}else{3};
        let top=if i==13{1}else{0};
        let status=match std::panic::catch_unwind(||{
            Solids::new().shape(Shape{vertices:vec![Vertex::new(Vec3::new(x,2.,3.),Vec3::new(0.,n,0.))],indices:vec![top;count]})
        }){
            Ok(_)=>0,Err(p)=>{
                let msg=p.downcast_ref::<String>().map(String::as_str).unwrap();
                2+["whole triangles","index past","not finite","not of unit"].iter().position(|q|msg.contains(q)).unwrap() as u32
            }
        };
        for w in [x.to_bits(),2f32.to_bits(),3f32.to_bits(),0,n.to_bits(),count as u32,top,status]{buf.extend(w.to_le_bytes());}
    }
    std::fs::write("mesh.bin",buf).unwrap();
}

use exact_game_3d::{Material,AlphaMode,Environment,Fill,Sun,Shadows,ShadowQuality,HIGH_CASCADE_BLEND_FRAC};
use exact_game_core::math::Vec3;
struct Lighting {
    sun:Option<((),Sun)>,fill:Option<((),Fill)>,environment:Option<((),Environment)>,
    shadows:Option<(Shadows,())>,mip_grad_scale:f32
}
const PAYLOAD:usize=128;
const NO_CAST:u64=8;
const BLENDED:u64=16;
include!("reference.rs");
fn cores(){
    let mut bytes=Vec::new();
    for i in 0..16u32{
        let w=Lighting{
            sun:(i&1!=0).then(|| ((),Sun::new(Vec3::new(1.,-2.,3.),21.))),
            fill:(i&2!=0).then(|| ((),Fill::new(Vec3::new(-3.,2.,1.),4.))),
            environment:(i&4!=0).then(|| ((),Environment::day())),
            shadows:Some((Shadows::new().quality(if i&8!=0{ShadowQuality::High}else{ShadowQuality::Standard}).filter_radius(2.),())),
            mip_grad_scale:0.5
        };
        bytes.extend(w.lights());
    }
    std::fs::write("lights.bin",bytes).unwrap();
    let mut bytes=vec![];
    for i in 0..12{
        let mut m=Material::new([1.;3]);
        m.double_sided=i&1!=0;
        m.casts=i&2==0;
        m.alpha=[AlphaMode::Opaque,AlphaMode::CutOut(0.5),AlphaMode::Blended][i/4];
        bytes.extend((class(&m) as u32).to_le_bytes());
    }
    std::fs::write("classes.bin",bytes).unwrap();
}

mod integral;
fn integrals(){
    let mut buf=vec![];
    let mut sample=|l:[f64;3],v:[f64;3],metal:f64,rough:f64|{
        let (a,b)=integral::pair(rough,v[1]);
        let (s,d)=integral::terms(l,v,0.75,metal,rough);
        for w in [l[0],l[1],l[2],v[0],v[1],v[2],0.75,metal,rough,a,b,s,d]{
            buf.extend(w.to_le_bytes());
        }
    };
    for i in 0..48usize{
        let rough=[0.0,0.045,0.2,0.5,0.85,1.2][i%6];
        let nv=[0.,0.0001,0.03,0.2,0.4,0.6,0.8,1.0][i/6];
        let v=integral::view(nv);
        let l=integral::view([-0.1,0.,0.5,0.8,1.][i%5]);
        let metal=[0.,1.,0.5][i%3];
        sample(l,v,metal,rough);
    }
    // Degenerate half vector, negative half-height and negative dot.
    // The last two view inputs force the polynomial clamps separately.
    sample([1.,0.,0.],[-1.,0.,0.],0.,0.5);
    sample([0.,0.25,0.],[0.,-0.5,0.],0.,0.5);
    sample([1.,0.25,0.],[-0.5,-0.25,0.],0.,0.5);
    sample([0.,0.5,0.],[0.,16.,0.],0.,1.);
    sample([0.,0.5,0.],[0.,1.1,0.],0.,0.5);
    std::fs::write("integral.bin",buf).unwrap();
}
