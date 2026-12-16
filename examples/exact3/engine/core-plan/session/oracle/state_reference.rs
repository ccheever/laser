// Preserve the downcasts and mutable references, replacing the large
// nested providers with observable loan identities for this probe.
use exact_core_plan::{ROOT_FONT, STATEFUL};
struct State(u64);
include!("stock_state.rs");

mod root_font {
    use super::*;
    pub(super) struct RootFont { pub host: u64 }
    type BodyFont = u64;
    type ActionError = u32;
    include!("stock_parts.rs");
}

fn scenarios<const SELECT: u32>() {
    for layout in 0..5 {
        for accepted in [false, true] {
            let outer: Option<Box<dyn core::any::Any>> = match layout {
                0 => None,
                1 => Some(Box::new(State(31))),
                2 => Some(Box::new((State(31), None::<root_font::RootFont>))),
                3 => Some(Box::new((State(31), Some(root_font::RootFont { host: 99 })))),
                _ => Some(Box::new(31_u64)),
            };
            let mut mount = MountedState::<SELECT>(outer);
            let initial = mount.as_ref().map_or(0, |row| row.0);
            if let Some(state) = mount.as_mut() { state.0 += 1; }
            let result = if accepted { Ok(()) } else { Err(12) };
            assert_eq!(mount.resized(103, result), result);
            let (after,font) = match mount.parts_mut() {
                Some((state,font)) => (state.0, font.map_or(0, |f| f.host)),
                _ => (0,0),
            };
            super::record("state_view",144,"",&[],&[SELECT as u64,layout,accepted as u64],
                          0,&[initial,after,font]);
        }
    }
}

pub fn cases() {
    scenarios::<0>();
    scenarios::<STATEFUL>();
    scenarios::<ROOT_FONT>();
    scenarios::<{STATEFUL|ROOT_FONT}>();
    scenarios::<{u32::MAX}>();
}
