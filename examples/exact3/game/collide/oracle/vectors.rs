use exact_game_collide::Part;
include!(concat!(env!("S"), "/cells.rs"));

fn main() {
    geometry();
    rounding();
    queries();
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
fn geometry(){
    use exact_game_collide::{overlaps,sweep_traced,Placed,Shape};
    use exact_game_math::{Vec3,Pose};
    let cases=[Shape::Sphere{radius:0.5},Shape::Capsule{radius:0.5,half_height:1.},Shape::Box{half:Vec3::ONE}];
    for (i,a) in cases.iter().enumerate(){
        for (j,b) in cases.iter().enumerate(){
            for (x,m,steps) in [(3.,0.,64),(1.5,0.,64),(0.25,1.,64),(3.,-5.,64),(3.,-5.,0)]{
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
