//! Independent results for both continuations and wraparound additions.
fn main() {
    for a in [0u64, 1, 2, u64::MAX, 1 << 63] {
        for b in [0, 1, 3, u64::MAX, 1 << 63] {
            for c in [0, 1, 3, u64::MAX] {
                for d in [0, 1, 5, u64::MAX] {
                    for side in [0, 1, u64::MAX] {
                        // The second XOR cancels b. Do not model its physical destination.
                        let result = if side == 0 {
                            (a ^ b).wrapping_add(c) ^ a
                        } else {
                            a.wrapping_add(d) ^ a ^ b
                        };
                        println!("{a} {b} {c} {d} {side} => {result}");
                    }
                }
            }
        }
    }
}
