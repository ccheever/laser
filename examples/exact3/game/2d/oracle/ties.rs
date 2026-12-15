// Rust permits either zero on an equal min/max. Probe the target's tie
// convention with runtime operands, independently of any game input.
#[inline(never)]
fn last_zero() -> bool {
    let (p,n) = std::hint::black_box((0.0f32,-0.0f32));
    let signs = [p.min(n), n.min(p), p.max(n), n.max(p)].map(f32::is_sign_negative);
    match signs {
        [true,true,false,false] => false,
        [true,false,true,false] => true,
        _ => panic!("unrecognized f32 minimum/maximum tie behavior {signs:?}"),
    }
}
