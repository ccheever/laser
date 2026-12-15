// Exercise the allocation contract independently of stacking semantics.
// Generate child counts first, then supply cumulative offsets to K.
mod k {
    include!(env!("CE_PAINT_RS"));
}

fn main() {
    let mut seed = 0xc07e125au32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let mut children = 0u64;
    let mut widest = 0u64;
    let mut nodes = [0; 64];
    for trial in 0..500_000 {
        let n = 2 + (draw() % 31) as usize;
        let mut total = 0;
        let mut width = 0;
        for i in 0..n {
            let count = draw() % 128;
            total += count;
            width = width.max(count);
            nodes[2*i] = draw();
            nodes[2*i+1] = total;
        }
        let targets = &mut nodes[..2*n];
        let room = k::ce_stack_room(targets, total).unwrap();
        assert_eq!(room as u32, width);
        assert_eq!(room >> 32, 3 * u64::from(total));
        children += u64::from(total);
        widest += u64::from(width);
        let invalid = match trial % 3 {
            0 => k::ce_stack_room(&targets[..2*n-1], total),
            1 => k::ce_stack_room(targets, total + 1),
            _ => {
                targets[1] = targets[3] + 1;
                k::ce_stack_room(targets, total)
            }
        };
        assert_eq!(invalid.unwrap(), u64::MAX);
    }
    println!("{children} {widest}");
}
