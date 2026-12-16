// Probe each operand order independently. Reusing a pair of operands lets
// LLVM fold reversed min/max calls together, losing the x86 zero-tie rule.
#[inline(never)]
fn measured_width(text:&str,size:f32,width:f32)->f32 {
    let unwrapped = text.chars().count() as f32 * size * 0.5;
    unwrapped.min(width)
}
#[inline(never)]
fn observed(t:f64,now:f64)->f64 { t.max(now) }

fn zero_rules()->(u32,u32) {
    static RULES:std::sync::OnceLock<(u32,u32)>=std::sync::OnceLock::new();
    *RULES.get_or_init(|| {
        use std::hint::black_box;
        let mut min=0;
        let mut max=0;
        for (bit,x,y) in [(0,0.0,-0.0),(1,-0.0,0.0)] {
            let w=measured_width(black_box(""),black_box(x),black_box(y));
            let t=observed(black_box(f64::from(x)),black_box(f64::from(y)));
            min|=(w.is_sign_negative() as u32)<<bit;
            max|=(t.is_sign_negative() as u32)<<bit;
        }
        (min,max)
    })
}
