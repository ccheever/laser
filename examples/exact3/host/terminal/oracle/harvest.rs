// Run as a Cargo example against the pinned library.
use exact_terminal::raster::sextant_char;
use std::io::Write;

fn main() {
    let mut f = std::fs::File::create(std::env::var_os("TERM_VECTORS").unwrap()).unwrap();
    // Includes every pattern in sextant_table_covers_all_64_patterns.
    for mask in 0..=u8::MAX {
        writeln!(f, "sextant {mask} {}", sextant_char(mask) as u32).unwrap();
    }
}
