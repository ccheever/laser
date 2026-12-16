use exact_game_core::{Camera,Lens,math::Vec3};
include!(concat!(env!("OUT_DIR"),"/original.rs"));
use view::ViewMath;
use producer::PixelView;
mod schedule {pub fn screen_matrix(_: [u32;2],_:f32)->[f32;16]{unreachable!()}}
use actual as refusal;
fn float_word(word:u32) -> u32 {
    if f32::from_bits(word).is_nan() { f32::NAN.to_bits() } else { word }
}
fn diagnostic(error:&(dyn std::any::Any + Send)) -> &str {
    if let Some(s)=error.downcast_ref::<String>() { s }
    else { error.downcast_ref::<&str>().unwrap() }
}
fn rejection(error:&(dyn std::any::Any + Send),now:&Camera,before:&Camera,input:&[u32;39])->u32 {
    let text=diagnostic(error);
    for (base,c) in [(0,now),(10,before)] {
        if let Err(e)=std::panic::catch_unwind(||c.lens.validate()) {
            assert_eq!(diagnostic(&*e),text);
            return base+field(text);
        }
    }
    if text.starts_with("lens ") { return 20+field(text) }
    if text=="attempt to divide by zero" { return 274 }
    if text.starts_with("pixel snapping needs") { return 273 }
    assert_eq!(text,refusal::pixel_fit(input[34],input[35],input[31],input[32]).to_string());
    272
}
fn field(text:&str)->u32 {
    match text.split('=').next().unwrap() {
        "lens height" | "lens fov_y"=>2, "lens near"=>3,
        "lens shift.x"=>4, "lens shift.y"=>5, _=>panic!("{text}"),
    }
}
include!("wire.rs");
fn row(name:&str, data:&[&[u32]]) {
    print!("{name}");
    for word in data.iter().flat_map(|x|x.iter()) {print!(" {word}")}
    println!()
}
fn check(now:Camera,before:Option<Camera>,surface:[u32;2],phase:f32,mode:u32,pixel:Option<PixelView>,p:Vec3,expected:u32){
    let b=before.as_ref();
    let input=request(&now,b,surface,phase,mode!=0,pixel,0);
    let result=std::panic::catch_unwind(|| if mode==0 {ViewMath::new::<0>(&now,b,surface,phase)}
        else {ViewMath::new_pixel::<0>(&now,b,surface,phase,pixel)});
    assert_eq!(result.is_err(),expected!=0);
    if let Ok(v)=result {
        if b.is_none() && mode==0 && phase==1.{
            let public=exact_game_render_core::ViewMath::of(&now,surface);
            assert_eq!(public.matrix().map(f32::to_bits).map(float_word),v.matrix().map(f32::to_bits).map(float_word));
        }
        let mixed=endpoint(&view::camera_at(&now,b,phase)).map(float_word);
        let mut words=view_words(&v);
        for i in (0..16).chain(22..25) { words[i]=float_word(words[i]) }
        for flip in [false,true] {row("flip",&[&words[..16],&[flip as u32],&v.mirrored(flip).matrix().map(f32::to_bits).map(float_word)])}
        row("camera",&[&input,&mixed,&words]);
        for (pair,snap,f) in [(false,false,0.125),(true,false,0.25),(true,true,0.5)] {
            let a=Vec3::new(-1.5,1.72,-4.);
            let q=query(p,a,f,snap,pair);
            let r=if pair{v.project_2d_pair(p,a,f,snap)}else{v.project(p).map(|x|(x,[0.;3]))};
            let (x,y)=r.unwrap_or_default();
            row("point",&[&words,&q,&[r.is_none() as u32],&x.map(f32::to_bits).map(float_word),&y.map(f32::to_bits).map(float_word)]);
        }
    }else{
        let reason=rejection(&*result.unwrap_err(),&now,b.unwrap_or(&now),&input);
        assert_eq!(reason,expected);
        row("bad_lens",&[&input,&[reason]])
    }
}

fn main() {
    more();
    metadata();
    let original_hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(move |error| {
        if error.location().map_or(false,|p|p.file().ends_with("reference.rs")) { original_hook(error) }
    }));
    catalog();
    print!("{}", include_str!(concat!(env!("OUT_DIR"), "/seeded.txt")));
    let id=RawPose::IDENTITY;
    let orth=Lens::orthographic(10.);
    let persp=Lens::perspective(1.,0.1);
    let point=Vec3::new(1.,2.,-10.);
    for lens in [orth,persp] {
        let plain=Camera::new(id,lens);
        for shift in [RawVec2::ZERO,RawVec2::new(0.2,-0.3),RawVec2::new(-0.,-0.)] {
            let now=Camera::new(id,lens.with_shift(shift));
            for z in [-10.,-80.,-f32::MIN_POSITIVE,0.,1.] {
                check(now,None,[800,600],1.,0,None,Vec3::new(1.,2.,z),0);
            }
            for phase in [0.,0.5,1.] {check(now,Some(plain),[800,600],phase,1,None,point,0)}
        }
        for field in 0..4 {
            for value in [0.,-0.,-1.,f32::from_bits(1),f32::from_bits(0x40490fda),std::f32::consts::PI,f32::MAX,f32::INFINITY,f32::NAN] {
                let mut bad=plain;
                let valid=match &mut bad.lens {
                    Lens::Orthographic{height,shift,..}=>match field {
                        0=>{*height=value;value.is_finite()&&value>0.},1=>continue,
                        2=>{shift.x=value;value.is_finite()},_=>{shift.y=value;value.is_finite()}},
                    Lens::Perspective{fov_y,near,shift,..}=>match field {
                        0=>{*fov_y=value;value>0.&&value<std::f32::consts::PI},
                        1=>{*near=value;value.is_finite()&&value>0.},
                        2=>{shift.x=value;value.is_finite()},_=>{shift.y=value;value.is_finite()}},
                    _=>unreachable!()
                };
                if valid {check(bad,None,[100,100],1.,0,None,point,0)}
                else {
                    check(bad,Some(plain),[100,100],0.,0,None,point,2+field);
                    check(plain,Some(bad),[100,100],1.,0,None,point,12+field);
                }
            }
        }
    }
    for hand in [true,false] {
        for cut in [true,false] {
            for phase in [0.,0.5,1.]{
                let cam=|x|Camera::new(RawPose{translation:Vec3::new(x,0.,0.),..id},Lens::orthographic(16.));
                check(cam(2.),Some(cam(if cut{2.}else{1.})),[256,256],phase,hand as u32,None,point,0)
            }
        }
    }
    // Multiple simultaneous failures must report the first Rust refusal.
    let mut a=Camera::new(id,persp);
    let mut b=Camera::new(id,orth);
    b.lens=Lens::orthographic(-1.);
    let tiny=PixelView{virtual_size:[2,2],integer_scale:true,bars:[0;4],snapping:true};
    for reason in 2..=5 {
        if let Lens::Perspective{fov_y,near,shift,..}=&mut a.lens {
            *fov_y=if reason==2{0.}else{1.};
            *near=if reason<=3{0.}else{1.};
            shift.x=if reason<=4{f32::INFINITY}else{0.};
            shift.y=f32::NAN;
        }
        check(a,Some(b),[1,1],0.,2,Some(tiny),point,reason);
        check(Camera::new(id,persp),Some(a),[1,1],1.,2,Some(tiny),point,10+reason);
    }
    let start=Camera::new(id,Lens::perspective(1.,1.));
    for (lens,reason) in [
        (Lens::perspective(2.5,1.),22),
        (Lens::perspective(1.,0.25),23),
        (persp.with_shift(RawVec2::new(f32::MAX,0.)),24),
        (persp.with_shift(RawVec2::new(0.,f32::MAX)),25)] {
        let lens=if reason>=24 { Lens::perspective(1.,1.).with_shift(lens.shift()) } else { lens };
        check(Camera::new(id,lens),Some(start),[1,1],2.,2,Some(tiny),point,reason);
    }
    for size in [[0,0],[0,1],[1,0],[0,2],[2,0]] {
        let pixel=PixelView{virtual_size:size,..tiny};
        check(Camera::new(id,orth),None,[1,1],1.,2,Some(pixel),point,
              if size.contains(&2) {272} else {274});
        check(start,None,[1,1],1.,2,Some(pixel),point,273);
    }
    check(Camera::new(id,orth),None,[u32::MAX;2],1.,2,Some(tiny),point,0);
    let mut seed=1u32;
    let mut rand=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);((seed>>8) as f32/8388608.)-1.};
    for i in 0..48 {
        let t=Vec3::new(rand()*10.,rand()*10.,rand());
        let q=RawQuat{x:rand(),y:rand(),z:rand(),w:rand()}.unit();
        let lens=if i%2==0 {orth}else{persp};
        let now=Camera::new(RawPose{translation:t,rotation:q,..id},lens.with_shift(RawVec2::new(rand(),rand())));
        let before=Camera::new(id,if i%3==0{Lens::orthographic(9.)}else{Lens::perspective(1.5,0.2)});
        check(now,Some(before),[723,568],rand().abs(),1,None,point,0)
    }
    let snapped=PixelView{virtual_size:[16,10],integer_scale:false,bars:[0;4],snapping:true};
    check(Camera::new(id,orth),None,[16,10],1.,2,Some(snapped),point,0);
    for surface in [[15,10],[16,9],[16,10],[17,11],[63,42],[98,32],[89,60]]{
        for snap in [false,true] {
            for int in [false,true] {
                let pixel=PixelView{virtual_size:[16,10],integer_scale:int,bars:[0;4],snapping:snap};
                let now=Camera::new(RawPose{translation:Vec3::new(-1.5,0.5,0.),..id},orth);
                check(now,None,surface,1.,2,Some(pixel),point,if int&&(surface[0]<16||surface[1]<10){272}else{0});
                if snap {check(Camera::new(id,persp),None,surface,1.,2,Some(pixel),point,273)}
            }
        }
    }
}

fn more(){
    use exact_game_render_core::{RenderFault,Place,refusal::{Refusal,Argument}};
    use exact_game_store::Component;
    row("place",&[&[Place::ID as u32,(Place::ID>>32) as u32,Place::LIST.0 as u32,(Place::LIST.0>>32) as u32,Place::INDEX,Place::CLASS as u32]]);
    let list = exact_game_render_core::list();
    let names = format!("{}\0{}\0{}",list.name,list.path,list.looks[0].name);
    let bytes: Vec<_> = names.bytes().map(u32::from).collect();
    row("list",&[&[list.id.0 as u32,(list.id.0>>32) as u32,list.looks[0].id as u32,
        (list.looks[0].id>>32) as u32,Place::INDEX,Place::CLASS as u32,list.looks.len() as u32,
        list.columns.len() as u32,list.resources.len() as u32,list.cues.len() as u32,
        list.deadlines.is_some() as u32],&bytes]);
    let all:&[u32]=include!(concat!(env!("OUT_DIR"),"/tags.rs"));
    for (n,i) in all.iter().enumerate() {
        let bits=1u128<<i;
        row("tag",&[&[n as u32,*i,bits as u32,(bits>>32) as u32,(bits>>64) as u32,(bits>>96) as u32]]);
    }
    let receipt:Refusal=include!(concat!(env!("OUT_DIR"),"/receipt.rs"));
    let mut v=vec![];
    receipt.write::<()>(|s|{v.extend(s.iter().map(|x|u32::from(*x)));Ok(())}).unwrap();
    row("receipt",&[&v]);
}
fn metadata(){
    use exact_game_render_core::Place;
    for (i,text) in [actual::role_name(Role::Color),actual::role_name(Role::DepthOnly),
          actual::sampled_name(Sampled::Color),actual::sampled_name(Sampled::Depth)].iter().enumerate(){
        let mut r=[0;11];r[0]=i as u32;r[1]=text.len() as u32;
        for (j,b) in text.bytes().enumerate(){r[2+j]=u32::from(b)}
        row("names",&[&r])
    }
    use exact_gpu_device::VertexFormat::*;
    let formats=[Float32,Float32x2,Float32x3,Float32x4,Uint32,Unorm8x4];
    let actual::Argument::Formats(encoded)=actual::VertexFormats(&formats).into() else {panic!()};
    for (f,tag) in formats.iter().zip(encoded){
        let text=format!("{}",actual::VertexFormats(&[*f]));
        let mut r=[0;12];r[0]=*f as u32;r[1]=tag.into();r[2]=text.len() as u32-2;
        for (i,b) in text[1..text.len()-1].bytes().enumerate(){r[3+i]=u32::from(b)}
        row("formats",&[&r])
    }
    let pose=|v:[u32;10]|{
        let a=v.map(f32::from_bits);
        Place(RawPose{translation:Vec3::new(a[0],a[1],a[2]),rotation:RawQuat{x:a[3],y:a[4],z:a[5],w:a[6]},scale:Vec3::new(a[7],a[8],a[9])})
    };
    for i in 0..10{
        for (a,b) in [(0.,-0.),(0.,1.),(f32::NAN,f32::NAN),(f32::INFINITY,f32::INFINITY)]{
            let mut x=[0;10];let mut y=x;
            x[i]=a.to_bits();y[i]=b.to_bits();
            row("equal",&[&x,&y,&[(pose(x)==pose(y)) as u32]]);
        }
    }
}

include!(concat!(env!("OUT_DIR"),"/catalog.rs"));

fn capture(index:u32, code:&str, args:&[actual::Argument], call:impl FnOnce()+std::panic::UnwindSafe) {
    use actual::Argument::*;
    let panic=std::panic::catch_unwind(call).unwrap_err();
    let mut text=if let Some(s)=panic.downcast_ref::<String>() {s.clone()}
        else {panic.downcast_ref::<&str>().unwrap().to_string()};
    let mut words=vec![index,args.len() as u32];
    for (i,a) in args.iter().enumerate(){
        let (tag,bits)=match a {
            Unsigned(x)=>(1,*x), Float(x)=>(2,u64::from(*x)), Text(_)=>(3,0),
            Signed(x)=>(4,*x as u64),
            Formats(_)=>{
                text=text.replacen("[Float32x2, Uint32]",&char::from((i+1) as u8).to_string(),1);
                (6,0)
            },
            _=>unreachable!()
        };
        words.extend_from_slice(&[tag,bits as u32,(bits>>32) as u32]);
    }
    assert!(code.len()+text.len()<=512, "oversize refusal {code}");
    words.push((code.len()+text.len()) as u32);
    words.extend(code.bytes().chain(text.bytes()).map(u32::from));
    row("diagnostic",&[&words])
}
