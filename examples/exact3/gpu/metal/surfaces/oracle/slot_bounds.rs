#[allow(dead_code, unused_imports)]
mod slots {
    include!("abi/gm_surface_slots.rs");
}
use slots::{GmPresentationLog, LaserError, gm_surfaces_log};

fn main() {
    for (count, head) in [(0, 0), (600, 599), (1, 600), (601, 0), (u32::MAX, 1)] {
        let mut row = GmPresentationLog { count, head, ..Default::default() };
        let before = row;
        let result = gm_surfaces_log(&mut row);
        if head >= 600 || count > 600 {
            assert_eq!(result, Err(LaserError::ContractViolation), "invalid log loan");
            assert_eq!(row, before);
        } else {
            assert_eq!(result, Ok(u32::from(count == 600)));
            assert_eq!(row.count, (count + 1).min(600));
            assert_eq!(row.head, (head + u32::from(count == 600)) % 600);
        }
        println!("loan {count} {head} {result:?}");
    }
}
