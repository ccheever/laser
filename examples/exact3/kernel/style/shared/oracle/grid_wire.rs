// Stock bytes for every subset, including the empty mask.
use exact_kernel_style::{
    style::grid::{GridPlacement, GridTracks},
    wire::codec::Writer,
};

fn main() {
    let columns = GridTracks::parse("none").unwrap();
    let rows = GridTracks::parse("2px").unwrap();
    let column = GridPlacement::parse("foo").unwrap();
    let row = GridPlacement::parse("auto / span 2").unwrap();
    for subset in 0..64u8 {
        let mut writer = Writer::new();
        if subset & 1 != 0 { writer.u8(4); }
        if subset & 2 != 0 { writer.tracks(&columns); }
        if subset & 4 != 0 { writer.tracks(&rows); }
        if subset & 8 != 0 { writer.placement(&column); }
        if subset & 16 != 0 { writer.placement(&row); }
        if subset & 32 != 0 { writer.u8(29); }
        print!("{subset:02x}");
        for byte in writer.into_vec() {
            print!("{byte:02x}");
        }
        println!();
    }
}
