use exact_game_collide::Part;
include!(concat!(env!("S"), "/cells.rs"));

fn main() {
    geometry();
    rounding();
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
