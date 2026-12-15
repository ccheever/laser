use exact_route::ViewportGeometry;
include!(env!("ROUTE_BINDINGS"));
fn main() {
    let mut seed = 0x0741u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for i in 0..10000 {
        let (width, x, w) = match i {
            0 => (900, 450, 0),
            1 => (860, 400, 32),
            2 => (u32::MAX, u32::MAX - 4, 10),
            _ => (next(), next(), next()),
        };
        for dual in [false, true] {
            for sep in [false, true] {
                let g = ViewportGeometry::with_separating_hinge(width, dual, sep, x, w);
                assert_eq!(
                    route_hinge(width, dual as u32, sep as u32, x, w).unwrap(),
                    g.hinge.map_or(0, |h| h.x_px)
                );
            }
        }
    }
    println!("40000 hinge cases passed");
}
