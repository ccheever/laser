use exact_game_core::math::Vec3;
use exact_game_spatial::Aabb;
mod exact;
fn main(){
    use std::io::Write;
    use exact::*;
    let mut out=std::io::BufWriter::new(std::io::stdout());
    let mut state=0x789ace73u32;
    let mut sample=||{
        state=state.wrapping_mul(1103515245).wrapping_add(12345);
        f32::from_bits(if state&0x7f800000==0x7f800000 {state^0x00800000}else{state})
    };
    for i in 0..64{
        let [x,y,z]=match i{
            0=>[0.,-0.,0.],1=>[f32::MAX,-f32::MAX,0.],2=>[f32::from_bits(1),0.,-f32::from_bits(2)],
            3=>[f32::MIN_POSITIVE,0.,f32::from_bits(0x7fffff)],4=>[1.,2.,3.],
            _=>[sample(),sample(),sample()],
        };
        let b=Aabb{min:Vec3::new(x.min(y),y.min(z),z.min(x)),max:Vec3::new(x.max(y),y.max(z),z.max(x))};
        let p=Vec3::new(z,x,y);
        for v in [x,y,z]{out.write_all(&v.to_le_bytes()).unwrap();}
        let a=Big::of(x);
        let c=Big::of(y);
        let gap=diff(x.max(y),x.min(y));
        let near=near2(&b,p);
        for val in [a,c,a.add(c),a.max(c).sub(a.min(c)),a.mul(c),gap,near]{out.write_all(&val.bytes()).unwrap();}
        let d=if x.abs()==f32::MAX{1.0}else{x.abs()};
        for v in [rounds(d,near),rounds(d,a.square())]{out.write_all(&[v as u8]).unwrap();}
    }
}
