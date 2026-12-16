use exact_game_collide::Part;
include!(concat!(env!("S"), "/cells.rs"));

fn main() {
    // Preserve the input sign on equality with either endpoint.
    let tiny=f64::from_bits(1);
    for (x,lo,hi) in [
        (-0.,0.,1.),(0.,-0.,0.),(-0.,-1.,0.),(0.,-1.,-0.),
        (-tiny,0.,1.),(tiny,0.,1.),(-tiny,-1.,-0.),(tiny,-1.,-0.),
        (f64::NEG_INFINITY,-1.,1.),(f64::INFINITY,-1.,1.)
    ] {
        let value=exact_game_data::refusal::clamp_f64(std::hint::black_box(x),lo,hi);
        println!("f64_to_bits(co_clamp(x: f64_from_bits({}),lo: f64_from_bits({}),hi: f64_from_bits({})))=={}",
                 x.to_bits(),lo.to_bits(),hi.to_bits(),value.to_bits());
    }
    format_vectors();
    witnesses::cases();
    unplaced_cases();
    pair_seeds::cases();
    wide_oracle::cases();
    receipt::cases();
    for (slot,arity,code) in include!(concat!(env!("S"),"/diagnostics.rs")) {
        println!("co_diagnostic(slot: {slot},arity: {arity})=={code}");
    }
    geometry();
    sweep_edges();
    rays();
    rounding();
    queries();
    terrain();
    revision::check();
    let mut seed = 0x37940u32;
    let mut draw = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed as i32 };
    for [x,y] in CELLS.into_iter().chain([[i32::MAX,i32::MAX],[4000000,-4000000]])
        .chain((0..24).map(|_| [draw(),draw()])) {
        let part = Part::cell([x,y]);
        let [a,b]=part.as_cell();
        let xy = ((a as u32 as u64)<<32) | b as u32 as u64;
        println!("co_cell_case(x: {}, y: {}, bits: {}, xy: {})",x as u32,y as u32,part.bits(),xy);
    }
    for i in [0,1,u32::MAX] {
        let p=Part::index(i);
        println!("co_part_as_index(co_part_index({i}))=={}",p.as_index());
    }
}
// At separation one, split the radius into two binary32 values so that
// the first advance lands exactly on half a unit. A second fixture has
// a one-ulp gap near one, where a quarter tolerance survives narrowing.
fn sweep_edges(){
    use exact_game_collide::{sweep_traced,Placed,Shape};
    use exact_game_math::{Pose,Vec3};
    let sphere=|radius,x| Placed::new(&Shape::Sphere{radius},Vec3::ZERO,
        &Pose{translation:Vec3::new(x,0.,0.),..Pose::IDENTITY}).unwrap();
    let r=f32::from_bits(0x3effffff);
    let s=f32::from_bits(0x32fdffff);
    for (x,a,b,len) in [(1.,r,s,0x3effffff),(1.,r,s,0x3f000000),(1.,r,s,0x3f000001),
                         (f32::from_bits(0x3f800001),0.5,0.5,0x3f800000)] {
        let length=f32::from_bits(len);
        let (hit,exhaust)=sweep_traced(&sphere(a,x),Vec3::new(-length,0.,0.),&sphere(b,0.),64);
        assert!(!exhaust);
        let distance=hit.map(|t|{assert!(t.exact); t.distance.to_bits()}).unwrap_or(u32::MAX);
        if len==0x3f000000 {assert_eq!(distance,len);}
        println!("co_advance(x: {},a: {},b: {},len: {len},want: {distance})",x.to_bits(),a.to_bits(),b.to_bits());
    }
}
fn geometry(){
    use exact_game_collide::{overlaps,sweep_traced,Placed,Shape};
    use exact_game_math::{Vec3,Pose};
    let cases=[Shape::Sphere{radius:0.5},Shape::Capsule{radius:0.5,half_height:1.},Shape::Box{half:Vec3::ONE}];
    for (i,a) in cases.iter().enumerate(){
        for (j,b) in cases.iter().enumerate(){
            for (x,m,steps) in [(3.,0.,64),(1.5,0.,64),(0.25,1.,64),(3.,-5.,64),(3.,-5.,0),(0.,0.,64)]{
                if x==0. && (i,j)!=(0,1) {continue;} // Sphere centered on a vertical capsule.
                let first=Placed::new(a,Vec3::ZERO,&Pose{translation:Vec3::new(x,0.,0.),..Pose::IDENTITY}).unwrap();
                let second=Placed::new(b,Vec3::ZERO,&Pose::IDENTITY).unwrap();
                let (hit,exhaust)=sweep_traced(&first,Vec3::new(m,0.,0.),&second,steps);
                let mut want=vec![overlaps(&first,&second) as u8,hit.is_some() as u8,exhaust as u8];
                if let Some(t)=hit {
                    for k in [t.distance,t.depth,t.point.x,t.point.y,t.point.z,t.normal.x,t.normal.y,t.normal.z] {want.extend(k.to_le_bytes());}
                    want.push(t.exact as u8);
                }
                let bytes=want.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("co_case(i: {i},j: {j},x: {},m: {},steps: {steps},want: b\"{bytes}\")",x.to_bits(),m.to_bits());
            }
        }
    }
}
include!(concat!(env!("S"),"/round.rs"));
fn rounding(){
    for x in [-1.00000001f64,1.00000001,0.99999999,-0.99999999,1e-55,-1e-55,f64::MAX,-f64::MAX] {
        for (up,r) in [(true,above(x)),(false,below(x))] {
            println!("co_outward(bits: {},up: {up})=={}",x.to_bits(),r.to_bits());
        }
    }
}
fn queries(){
    use exact_game_collide::{Contact,Contacts,Filter,Hit,Phase,ray_direction};
    use exact_game_core::Entity;
    use exact_game_math::Vec3;
    let e=|index|Entity{index,generation:0};
    for phase in [Phase::Began,Phase::Ended] {
        let c=Contact::new(Entity{index:1,generation:99},Entity{index:17,generation:42},phase);
        let wire=exact_game_data::encode(&Contacts::new(vec![c]));
        let bytes=wire.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("co_wire_contact(a: {},b: {},phase: {},wire: b\"{bytes}\")",(1u64<<32)|99,(17u64<<32)|42,phase as u32);
    }
    let given=include!(concat!(env!("S"),"/contacts.rs"));
    let lit=|items:&[Contact]|items.iter().flat_map(|c|[c.low.index as u8,c.high.index as u8,c.phase as u8]).map(|x|format!("\\x{x:02x}")).collect::<String>();
    let ordered:Vec<_>=Contacts::new(given.clone()).iter().copied().collect();
    println!("co_contact_case(rows: b\"{}\",want: b\"{}\")",lit(&given),lit(&ordered));
    std::panic::set_hook(Box::new(|_|{}));
    assert!(std::panic::catch_unwind(||Contacts::new(vec![given[0],given[0]])).is_err());
    println!("co_repeat_case()");
    for (a,b) in [(0,0),(1,2),(2,1)]{
        let rc=std::panic::catch_unwind(||Contact::new(e(a),e(b),Phase::Began)).map(|c|(c.low.index!=a) as u32).unwrap_or(311);
        println!("co_pair_order(a: {a},b: {b})=={rc}");
    }
    for (i,f) in [Filter::layers(2),Filter::layers(2).sensors(),Filter::EVERY,Filter::layers(2).except(e(0))].into_iter().enumerate(){
        for on in [0,1,2,3]{
            for sensor in [false,true]{
                println!("co_allows(excluded: {},mask: 2,layers: {on},sensor: {sensor},sensors: {},unlayered: {},seeds: 0)=={}",i==3,i==1||i==2,i==2,f.allows(e(0),on,sensor));
            }
        }
    }
    let hit=|x:f32,i:u32,p:Option<u32>|{let mut h=Hit::new(e(i),x,Vec3::ZERO,Vec3::ZERO,0.); h.part=p.map(Part::index);h};
    for (x,y,a,b,i,j) in [(-0.,0.,2,1,None,None),(-3.,-1.,2,1,None,None),(1.,1.,0,1,None,None),(1.,1.,1,1,None,Some(0)),(1.,1.,1,1,Some(0),None),(1.,1.,1,1,Some(2),Some(1)),(2.,2.,1,1,None,None),(f32::NAN,3.,1,1,None,None)]{
        let rc=(hit(x,a,i).order(&hit(y,b,j)) as i8)+1;
        println!("co_order(x: {},y: {},a: {a},b: {b},has_a: {},has_b: {},i: {},j: {})=={rc}",x.to_bits(),y.to_bits(),i.is_some(),j.is_some(),i.unwrap_or(0),j.unwrap_or(0));
    }
    for (x,m,v) in [(f32::NAN,-1.,0.),(0.,-1.,0.),(0.,0.,0.),(0.,1.,1.)]{
        let rc=std::panic::catch_unwind(||ray_direction(Vec3::new(x,0.,0.),Vec3::new(v,0.,0.),m)).err().map(|err|{
            let msg=err.downcast_ref::<String>().map(String::as_str).or_else(||err.downcast_ref::<&str>().copied()).unwrap();
            if msg.contains("origin"){308}else if msg.contains("greatest"){309}else{assert!(msg.contains("direction"));310}
        }).unwrap_or(0);
        println!("co_ray_check(x: {},y: 0,z: 0,max: {},unit: {})=={rc}",x.to_bits(),m.to_bits(),v!=0.);
    }
}
fn terrain(){
    use exact_game_collide::{Heightfield,Source,Changes,Shape,Placed};
    use exact_game_core::Entity;
    use exact_game_math::{Vec3,Pose};
    use exact_game_data::Hasher;
    use std::cell::RefCell;
    let sampled=RefCell::new(Vec::new());
    let h=Heightfield::new(Entity::default(),1,Vec3::ZERO,1.,[-1,0],[2,1],|p|{sampled.borrow_mut().push(p);0.}).versioned(5);
    let mut seen=None;
    for v in [0,1] {
        let kept=h.changes(&mut seen,&mut |_,_,_|{});
        println!("co_grid_case(seen: {},want: {kept})",v!=0);
    }
    for x in [-2.,-1.,-0.5,0.,0.25,1.,1.5,2.,3.]{
        sampled.borrow_mut().clear();
        let pt=Placed::new(&Shape::Sphere{radius:0.},Vec3::ZERO,&Pose{translation:Vec3::new(x,0.,0.5),..Pose::IDENTITY}).unwrap();
        let hit=h.overlaps(&pt);
        let list=sampled.borrow();
        let cells=list.chunks_exact(4).map(|chunk|format!("\\x{:02x}",(chunk[0][0]+1) as u8)).collect::<String>();
        println!("co_terrain_case(x: {},cells: b\"{cells}\",hit: {hit})",x.to_bits());
    }
    let mut digest=Hasher::new();
    for y in [0.,0.,f32::NAN,1.] {digest.u64(y.to_bits() as u64)}
    println!("co_digest_case(want: {})",digest.finish());
}
mod revision {
    use exact_game_collide::{self as collide,Collider,Shape};
    use exact_game_core::{Game,Identity,Input,Registration,Sim,Transform,World};
    use exact_game_math::{Vec3,Pose};
    use exact_game_spatial::{Grid,Layers,Extent};
    struct Two;
    impl Grid for Two{const CELL:f32=2.; const COARSE:u32=64;}
    struct Empty;
    impl Game for Empty{
        type Args=();
        fn registration()->Registration{collide::register::<Two>(Registration::new())}
        fn setup(_: &mut World,_:&()){}
        fn tick(_: &mut World,_:&Input,_:&()){}
    }
    pub fn check(){
        let mut sim=Sim::new::<Empty>((),1,Identity::default()).unwrap();
        sim.edit(|w|{
            let e=w.spawn(Transform(Pose::IDENTITY));
            w.propagate();
            for (i,on) in [Some(0),Some(3),Some(3),None].into_iter().enumerate(){
                if let Some(on)=on{w.insert(e,Collider::new(Shape::Box{half:Vec3::ONE}).on(on));}else{w.remove::<Collider>(e);}
                collide::refresh(w);
                let bits=w.get::<Layers>(e).map_or(u32::MAX,|v|v.0);
                println!("co_revision_case(step: {i},mask: {bits},extent: {})",w.has::<Extent>(e));
            }
        });
    }
}
include!(concat!(env!("S"),"/rotations.rs"));
fn rays(){
    use exact_game_collide::{Shape,Placed,ray};
    use exact_game_math::{Vec3,Pose,Quat};
    for words in [UNIT,PAST,LENGTH_TWO] {
        let [x,y,z,w]=words.map(f32::from_bits);
        let q=Quat{x,y,z,w};
        println!("co_norm_case(x: {},y: {},z: {},w: {},want: {})",words[0],words[1],words[2],words[3],q.dot(q).to_bits());
    }
    let s=Placed::new(&Shape::Sphere{radius:0.5},Vec3::ZERO,&Pose::IDENTITY).unwrap();
    for x in [-3.,-0.5,-0.25,0.,0.25,1.] {
        for distance in [0.,1.,4.]{
            let h=ray(Vec3::new(x,0.,0.),Vec3::X*2.,distance,&s);
            let bytes=h.into_iter().flat_map(|t|[t.distance,t.depth,t.point.x,t.point.y,t.point.z,t.normal.x,t.normal.y,t.normal.z]).flat_map(f32::to_le_bytes).map(|b|format!("\\x{b:02x}")).collect::<String>();
            println!("co_ray_case(x: {},max: {},want: b\"{bytes}\")",x.to_bits(),distance.to_bits());
        }
    }
}
mod receipt {
    use exact_game_core::data::refusal::{Argument,Refusal};
    include!(concat!(env!("S"),"/receipt_fixture.rs"));
    fn args(r:&Refusal,v:&mut Vec<u8>){
        v.push(if v.is_empty(){0}else{5});
        v.extend_from_slice(r.code.as_bytes());
        for a in &r.arguments{
            let (tag,n)=match a{
                Argument::Unsigned(x)=>(1,*x),
                Argument::Float(x)=>(2,*x as u64),
                Argument::Float64(x)=>(7,*x),
                Argument::Text(s)=>(3,s.len() as u64),
                Argument::Nested(r)=>{args(r,v);continue},
                _=>unreachable!()
            };
            v.push(tag);
            v.extend(n.to_le_bytes());
            if let Argument::Text(s)=a {v.extend(s.as_bytes())}
        }
    }
    fn sample(r:&Refusal,w:&[u8]){
        let mut a=Vec::new();
        args(r,&mut a);
        let status=match check_wire(w,r){Ok(())=>0,Err(s) if s.contains("missing")=>1,Err(_)=>2};
        let lit=|v:&[u8]|v.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("co_wire_case(args: b\"{}\",wire: b\"{}\",expected: {status})",lit(&a),lit(w));
    }
    pub fn cases(){
        let all=fixture();
        let expected=all.iter().find(|r|r.code=="E0311").unwrap();
        let want=encode(expected);
        let lit=|v:&[u8]|v.iter().map(|x|format!("\\x{x:02x}")).collect::<String>();
        let old=std::panic::take_hook();
        std::panic::set_hook(Box::new(|_|{}));
        for payload in [Ok(()),std::panic::catch_unwind(||std::panic::panic_any(encode(expected))),
                        Err(Box::new(expected.clone())),Err(Box::new(all.iter().find(|r|*r!=expected).unwrap().clone()))] {
            let (kind,got)=match &payload {
                Ok(())=>(0,Vec::new()),
                Err(e)=>match e.downcast_ref::<Refusal>() {
                    Some(r)=>(1,encode(r)),None=>(2,e.downcast_ref::<Vec<u8>>().unwrap().clone())
                }
            };
            let status=match check_receipt(payload,expected) {
                Ok(())=>0,Err(e) if e.contains("missing")=>1,Err(e) if e.contains("not shared")=>2,Err(_)=>3
            };
            println!("co_payload(kind: {kind},got: b\"{}\",want: b\"{}\")=={status}",lit(&got),lit(&want));
        }
        std::panic::set_hook(old);
        for r in &all{sample(r,&encode(r))}
        let r=all.iter().find(|r|r.code=="E0311").unwrap();
        sample(r,&zero_argument_bytes(&encode(r)));
        sample(all.iter().find(|r|r.code=="E0311").unwrap(),&[]);
        if let Some(r)=all.iter().find(|r|r.code=="E0353"){sample(r,&encode(all.last().unwrap()))}
    }
}

mod wide_oracle {
    include!(concat!(env!("S"),"/wide_cases.rs"));
    pub fn cases(){
        for (x,y,z) in [(0.,1.,0.),(1.,1.,1.),(1.,-1.,1.),(-2.,3.,2.),(0.,-7.,-0.),(5.,9.,-5.),
                        (1.,2.,f64::from_bits(1f64.to_bits()-1)),(1.,2.,f64::from_bits(1f64.to_bits()+1))] {
            let v=W::new(x,y,z).across();
            let bytes=[x,y,z,0.,0.,0.,v.x,v.y,v.z].into_iter().flat_map(f64::to_le_bytes)
                .map(|x|format!("\\x{x:02x}")).collect::<String>();
            println!("co_wide_case(op: 9,words: b\"{bytes}\",ok: true)");
        }
        for a in [W::new(-3.,4.,-2.),W::ZERO,W::new(-0.,0.,1.),W::new(f64::NAN,-4.,2.),W::new(f64::NAN,f64::NAN,f64::NAN),W::new(f64::INFINITY,0.,0.)] {
            let b=if a.x.to_bits()==(-0.0f64).to_bits(){W::new(0.,-0.,-1.)}else{W::new(2.,-2.,7.)};
            let scalar=|x|W::new(x,0.,0.);
            for (op,v) in [Some(scalar(a.at(2))),Some(scalar(a.dot(b))),Some(scalar(a.length())),Some(scalar(a.most())),Some(a.cross(b)),Some(a.abs()),Some(a.max(b)),Some(a.min(b)),a.unit(),Some(a.across()),Some(a+b),Some(a-b),Some(-a),Some(a*b.x),Some(W::of(a.narrow())),Some(W::of(a.narrow()))].into_iter().enumerate(){
                // Arithmetic NaN payloads are unspecified. Check the exact outputs
                // of min/max, finite magnitudes and rejected normalization here.
                if !a.x.is_finite() && !(matches!(op,6|7) || (op==3 && !a.most().is_nan()) || (op==8 && v.is_none())) {continue}
                let words=|v:W|if op==15 {[v.x,v.y,v.z].map(|k|(k as f32).to_bits() as u64)}else{[v.x,v.y,v.z].map(f64::to_bits)};
                let w=v.unwrap_or_default();
                let result=if op==14{[w.x,w.y,w.z].map(|k|(k as f32).to_bits() as u64)}else{[w.x,w.y,w.z].map(f64::to_bits)};
                let bytes=words(a).into_iter().chain(words(b)).chain(result).flat_map(u64::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
                println!("co_wide_case(op: {op},words: b\"{bytes}\",ok: {})",v.is_some());
            }
        }
    }
}

mod pair_seeds {
    struct Placed(u32);
    impl Placed { fn seeds(&self)->u32 { self.0 } }
    include!(concat!(env!("S"),"/seeds.rs"));
    pub fn cases() {
        for (a,b) in [(0,0),(1,0),(0,2),(15,22)]{
            println!("co_pair_seeds(left: {a},right: {b})=={}",seeds(&Placed(a),&Placed(b)));
        }
    }
}

fn unplaced_cases(){
    use exact_game_collide::{Unplaced,Shape};
    use exact_game_math::{Pose,Vec3};
    let s=Shape::Sphere{radius:-1.};
    for (i,(err,a,b)) in [(Unplaced::Size(s),format!("{s:?}"),String::new()),
    (Unplaced::Pose(Pose::IDENTITY),format!("{:?}",Pose::IDENTITY),String::new()),
    (Unplaced::Offset(Vec3::X),format!("{:?}",Vec3::X),String::new()),
    (Unplaced::Stretched{shape:s,scale:Vec3::Y},format!("{s:?}"),format!("{:?}",Vec3::Y))].into_iter().enumerate(){
        println!("co_display_case(tag: {},a: b\"{a}\",b: b\"{b}\",want: b\"{err}\")",i+1);
    }
}

include!(concat!(env!("S"),"/geometry.rs"));
use exact_game_collide::Seed;
fn has(mask:u32,seed:Seed)->bool {mask & (1 << seed as u32)!=0}
mod refusal {
    pub fn triangles()->! { panic!("unexpected triangle/triangle reference pair") }
}
mod witnesses {
    use super::{near::*,wide::W};
    fn core(c:Core)->[u64;17] {
        let mut words=[0;17];
        let mut put=|i:usize,p:W|words[i..i+3].copy_from_slice(&[p.x,p.y,p.z].map(f64::to_bits));
        words[0]=match c {
            Core::Point(p)=>{put(2,p);0}
            Core::Segment(a,b)=>{put(2,a);put(5,b);1}
            Core::Box{c,axes,half}=>{put(2,c);for i in 0..3 {put(5+i*3,axes[i]);}put(14,half);2}
            Core::Triangle(t,_)=>{for i in 0..3 {put(2+i*3,t[i]);}3}
        };
        words
    }
    pub fn cases(){
        use Core::*;
        let v=W::new;
        let tri=Triangle([W::ZERO,W::X*4.,W::Y*3.],Facet(&Triangles));
        let box1=Box{c:W::ZERO,axes:[W::X,W::Y,W::Z],half:v(1.,2.,3.)};
        let mut pairs=vec![];
        for (x,y) in [(-1.,-1.),(5.,-1.),(-1.,4.),(2.,-1.),(-1.,1.),(4.,2.),(1.,1.)] {
            pairs.push((Point(v(x,y,1.)),tri,0));
        }
        for (a,b) in [(v(1.,1.,-3.),v(1.,1.,3.)),(v(1.,1.,0.),v(2.,1.,0.)),(v(-5.,3.,-1.),v(5.,3.,1.)),(v(-4.,-3.,-5.),v(3.,5.,4.)),(v(2.,1.,-1.),v(2.,1.,-1.))] {
            let s=Segment(a,b);
            pairs.extend([(s,tri,0),(box1,s,0),(s,box1,4096)]);
        }
        for (p,q) in [(v(0.,-1.,1.),v(0.,2.,1.)),(v(0.,2.,1.),v(0.,3.,1.)),(v(2.,-1.,1.),v(2.,1.,1.)),(W::ZERO,W::ZERO),(W::ZERO,W::X)] {
            for seeds in [0,512] {pairs.push((Segment(-W::X,W::X),Segment(p,q),seeds));}
        }
        pairs.extend([(tri,box1,0),(box1,tri,4096),(Point(W::Y),Point(W::Y),0)]);
        for (a,b,seeds) in pairs {
            let n=near(&a,&b,seeds);
            let (d,axis)=depth(&a,&b,seeds);
            let (c,r)=a.reach();
            let want=[n.a.x,n.a.y,n.a.z,n.b.x,n.b.y,n.b.z,n.d,d,axis.x,axis.y,axis.z,c.x,c.y,c.z,r];
            let bytes=core(a).into_iter().chain(core(b)).chain(want.map(f64::to_bits))
                .flat_map(u64::to_le_bytes).map(|x|format!("\\x{x:02x}")).collect::<String>();
            println!("co_witness_case(seed: {seeds},bytes: b\"{bytes}\")");
        }
    }
}

fn format_vectors(){
    fn emit(code:u32,n:u32,msg:String){
        let bytes=msg.bytes().map(|x|format!("\\x{x:02x}")).collect::<String>();
        println!("co_format_case(code: {code},n: {n},msg: b\"{bytes}\")");
    }
    include!(concat!(env!("S"),"/formats.rs"));
}
