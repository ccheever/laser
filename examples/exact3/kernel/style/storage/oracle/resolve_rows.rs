// Exercise the typed conversions outside the scalar fixture as well.
// Install this same example in the stock and forwarded workspaces.
use exact_kernel_style::{style::relative::Unit, StyleId, StyleMask, StyleProps};

fn main() {
    for id in StyleId::ALL {
        let mut live = StyleProps::default();
        live.written = StyleMask::ALL;
        live.relative.put(id, Some((Unit::Em, 2.)));
        for px in [1., 1., 2., -0., 0., -1., f32::INFINITY] {
            let changed = live.set_resolved(id, px);
            assert_eq!(live.written, StyleMask::ALL);
            assert_eq!(live.relative.get(id), Some((Unit::Em, 2.)));
            println!(
                "{} {:08x} {changed} {:?} {:?}",
                id.bit(),
                px.to_bits(),
                live.mask.words,
                live.get(id)
            );
        }
    }
}
