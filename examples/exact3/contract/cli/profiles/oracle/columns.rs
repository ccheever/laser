use contract::{terminal, watch};
use exact_kernel_style::{PropId, StyleId};

fn main() {
    for row in StyleId::ALL {
        let code = terminal::admission(row).map_or(u32::MAX, |a| a as u32);
        println!(
            "style\t{}\t{}\t{}\t{}",
            row.bit(),
            code,
            watch::admits(row) as u32,
            row.name()
        );
    }
    for row in PropId::ALL {
        println!(
            "prop\t{}\t{}\t{}",
            row as u32,
            watch::admits_prop(row) as u32,
            row.name()
        );
    }
}
