// Two bits from the target's Rust lowering. Bit 0 covers (+0,-0),
// bit 1 covers (-0,+0). The lookup is independent of the live arguments.
fn zero_rules()->(u32,u32){
    use std::hint::black_box;
    let (p,n)=black_box((0.0_f32,-0.0_f32));
    let min=(p.min(n).is_sign_negative() as u32)|((n.min(p).is_sign_negative() as u32)<<1);
    let (p,n)=black_box((0.0_f64,-0.0_f64));
    let max=(p.max(n).is_sign_negative() as u32)|((n.max(p).is_sign_negative() as u32)<<1);
    (min,max)
}
