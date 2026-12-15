use exact_game_physics_core::wide::*;
use exact_game_math::{Vec3,Quat,Pose};
pub fn f(a:f32)->String{format!("f32_from_bits({})",a.to_bits())}
fn d(a:f64)->String{format!("f64_from_bits({})",a.to_bits())}
pub fn v(a:Vec3)->String{format!("GMV3(x: {}, y: {}, z: {})",f(a.x),f(a.y),f(a.z))}
fn q(a:Quat)->String{format!("GMQuat(x: {}, y: {}, z: {}, w: {})",f(a.x),f(a.y),f(a.z),f(a.w))}
pub fn pose(a:Pose)->String{format!("GMPose(t: {}, q: {}, s: {})",v(a.translation),q(a.rotation),v(a.scale))}
pub fn p(a:Point)->String{let [x,y,z]=a.0;format!("PcPoint(x: {}, y: {}, z: {})",d(x),d(y),d(z))}
fn point(call:&str,a:Point){println!("pc_wide_point(a: pc_{call}, b: {})",p(a));}
fn scalar(call:&str,a:f64){println!("pc_wide_scalar(a: pc_{call}, bits: {})",a.to_bits());}
fn vec3(call:&str,a:Vec3){println!("pc_wide_vec(a: pc_{call}, b: {})",v(a));}
pub fn cases(){
    // One ULP above the binade start, plus half an ULP. If a
    // correction is required, tied corners retain mask traversal order.
    let a=Pose::IDENTITY;
    let b=Pose{translation:Vec3::new(0.09375,0.09375,0.0),
        rotation:Quat{w:1.0000001,..Quat::IDENTITY},..a};
    let c=Pose{translation:Vec3::new(524288.,524288.,0.),..a};
    for n in [Point([0.,0.,1.]),Point([0.,1.,0.]),Point([1.,1.,0.]).unit()]{
        let mut anchor=Anchor::new(a,b,0.125,false,true);
        anchor.normal=n;
        anchor.gap=0.0001;
        anchor.depth=0.00001;
        println!("pc_wide_anchor(a: {}, b: {}, c: {}, translating: true, n: {}, pos: {}, ori: {})",
            pose(a),pose(b),pose(c),p(n),v(anchor.position(c)),q(anchor.orientation(c.rotation)));
    }
    vec3(&format!("from_segment(p: {}, a: {}, b: {})",v(Vec3::X),v(Vec3::ZERO),v(Vec3::X)),
         from_segment(Vec3::X,[Vec3::ZERO,Vec3::X]));
    let start=Pose{translation:Vec3::new(-1.,0.,0.),..a};
    let vel=Vec3::new(1.0000001,0.,0.);
    let h=0.9999999;
    vec3(&format!("advance_origin(start: {}, end: {}, centre: {}, v: {}, h: {})",
            pose(start),q(start.rotation),v(Vec3::X),v(vel),f(h)),
            advance_origin(start,start.rotation,Vec3::X,vel,h));
    for x in [0.,-0.,0.1,-0.1,1.123456789,-f64::MIN_POSITIVE,1e40,-1e40]{
        println!("pc_wide_lower(a: {}, bits: {})",d(x),lower(x).to_bits());
    }
    for a in [Point::ZERO,Point([-0.,-2.,2.]),Point([1.5,2.75,1e-50]),Point([1e10,-1.,3e10])]{
        let b=Point([3.,-1.,4.]);
        let (x,y)=(p(a),p(b));
        point(&format!("point_add(a: {x}, b: {y})"),a+b);
        point(&format!("point_sub(a: {x}, b: {y})"),a-b);
        point(&format!("point_neg({x})"),-a);
        point(&format!("point_mul(a: {x}, k: 3.0)"),a*3.);
        point(&format!("point_div(a: {x}, k: 3.0)"),a/3.);
        point(&format!("point_cross(a: {x}, b: {y})"),a.cross(b));
        scalar(&format!("point_dot(a: {x}, b: {y})"),a.dot(b));
        scalar(&format!("point_length_squared({x})"),a.length_squared());
        scalar(&format!("point_length({x})"),a.length());
        point(&format!("point_unit({x})"),a.unit());
        vec3(&format!("point_to_vec({x})"),a.to_vec());
        point(&format!("anchor_principal({x})"),Anchor::principal(a));
        let t=a.to_vec();
        for r in [Quat::IDENTITY,Quat::from_axis_angle(Vec3::Z,0.73)]{
            point(&format!("turn(q: {}, v: {x})",q(r)),turn(r,a));
            point(&format!("rotate_unit(q: {}, v: {x})",q(r)),rotate_unit(r,a));
            let start=Pose{translation:t,rotation:r,..Pose::IDENTITY};
            let end=Pose{translation:Vec3::X,rotation:Quat::from_axis_angle(Vec3::Y,1.23),..Pose::IDENTITY};
            let next=Pose{translation:Vec3::new(524288.,-1.875,1.125),..end};
            let (s,e)=(pose(start),pose(end));
            vec3(&format!("advance_origin(start: {s}, end: {}, centre: {}, v: {}, h: {})",
                q(end.rotation),v(t),v(Vec3::Y),f(0.125)),advance_origin(start,end.rotation,t,Vec3::Y,0.125));
            vec3(&format!("from_segment(p: {}, a: {}, b: {})",v(Vec3::Y),v(t),v(-t)),from_segment(Vec3::Y,[t,-t]));
            let axis=SupportAxis::new(start,t,b).through(end);
            println!("pc_wide_axis(a: pc_support_axis_through(axis: pc_support_axis_new(pose: {s}, origin: {}, n: {y}), local: {e}), dir: {}, offset: {}, length: {})",
                v(t),p(axis.direction),axis.offset.to_bits(),axis.length.to_bits());
            for translating in [false,true]{
                let mut anchor=Anchor::new(start,end,0.125,false,translating);
                anchor.normal=b.unit();
                anchor.gap=0.0001;
                anchor.depth=0.00001;
                println!("pc_wide_anchor(a: {s}, b: {e}, c: {}, translating: {translating}, n: {}, pos: {}, ori: {})",
                    pose(next),p(anchor.normal),v(anchor.position(next)),q(anchor.orientation(next.rotation)));
            }
        }
    }
}
