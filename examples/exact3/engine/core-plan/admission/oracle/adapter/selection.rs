use crate::admission_abi::ffi;
#[cfg(exact_core_no_std)]
#[allow(unused_imports)]
use crate::vocab::no_std_prelude::*;
use exact_core::layout_seam::LayoutDriver;
use exact_plan::{Opcode, Plan};

pub fn direct(body: &[u8], load: Opcode) -> Option<u32> {
    let value = crate::admission_abi::ffi::cp_direct(body, load as u8).unwrap();
    (value != 0).then_some(value as u32)
}

/// Whether a plan needs a session; `opcodes` is the links' admitted opcode names.
pub fn needs_session(p: &Plan, usage: &crate::Counts, opcodes: fn(&str) -> bool) -> bool {
    if ffi::cp_needs_session(
        p.regions.len() as u32,
        p.component_defs.len() as u32,
        p.component_uses.len() as u32,
        p.slots.len() as u32,
        p.resources.len() as u32,
        p.actions.len() as u32,
        p.derives.len() as u32,
        p.timers.len() as u32,
    )
    .unwrap()
    {
        return true;
    }
    for key in usage.keys() {
        match ffi::cp_admission_usage(key.as_bytes()).unwrap() {
            0 => (),
            1 => return true,
            2 => {
                if opcodes(&key[7..]) {
                    return true;
                }
            }
            _ => unreachable!(),
        }
    }
    false
}
pub(super) fn build_layout_driver(
    p: &Plan,
    links: crate::Links,
    override_driver: Option<Box<dyn LayoutDriver>>,
    #[cfg(exact_tier2_text)] shaper_hook: Option<exact_core::layout_seam::ShaperAttachHook>,
) -> Result<Option<Box<dyn LayoutDriver>>, String> {
    let grid = links.styles.and_then(|s| s.grid);
    let math = links.styles.and_then(|s| s.math);
    let typography = links.styles.and_then(|s| s.typography);
    #[cfg(exact_tier2_text)]
    let shaper = shaper_hook.is_some();
    #[cfg(not(exact_tier2_text))]
    let shaper = false;
    let mut last = 0;
    let mut measures = false;
    let mut value = Ok(override_driver);
    loop {
        last = ffi::cp_admission_driver(
            last,
            value.is_ok(),
            matches!(value, Ok(Some(_))),
            links.layout.is_some(),
            shaper,
            grid.is_some(),
            math.is_some(),
            typography.is_some(),
            links.product.is_some(),
            measures,
        )
        .unwrap();
        value = match last {
            0 | 8 | 9 => return value,
            1 => value,
            2 => Ok(Some(links.layout.unwrap()())),
            #[cfg(exact_tier2_text)]
            3 => shaper_hook.unwrap()(value?.unwrap()).map(Some),
            4 => (grid.unwrap().configure)(p, value?.unwrap()).map(Some),
            5 => math.unwrap()(value?.unwrap()).map(Some),
            6 => {
                measures = crate::measures_typography(p);
                value
            }
            7 => typography.unwrap()(value?.unwrap()).map(Some),
            _ => unreachable!(),
        };
    }
}
