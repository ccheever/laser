fn main() {
    use std::hint::black_box;
    for a in [0.0f32,-0.0] {
        for b in [0.0f32,-0.0] {
            let (x,y)=(black_box(a),black_box(b));
            println!("{} {} {} {}",x.to_bits(),y.to_bits(),
                     x.min(y).to_bits(),x.max(y).to_bits());
        }
    }
}
