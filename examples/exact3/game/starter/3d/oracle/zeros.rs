mod k {include!(concat!(env!("PORT"),"/native/port.rs"));}
fn main(){
    let mut pairs=0;
    for x in [0.0f32,-0.0] {
        for y in [0.0f32,-0.0] {
            let (x,y)=std::hint::black_box((x,y));
            assert_eq!(x.min(y).to_bits(),k::gm_min(x,y).unwrap().to_bits());
            assert_eq!(x.max(y).to_bits(),k::gm_max(x,y).unwrap().to_bits());
            pairs+=1;
        }
    }
    println!("{pairs}");
}
