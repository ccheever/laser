use crate::{rc_native as k, Renderer};
use exact_game_core::{data::refusal::Fragment, ViewId};
#[derive(Default)]
pub(crate) struct Lit {
    state: [u64; 2],
}
impl Lit {
    pub(crate) fn state(&mut self, view: ViewId, posted: bool, dropped: [bool; 2]) {
        k::rc_lit(&mut self.state, 0, view.0, posted, dropped[0], dropped[1]).unwrap();
    }
    pub(crate) fn unask(&mut self, view: ViewId) {
        k::rc_lit(&mut self.state, 1, view.0, false, false, false).unwrap();
    }
    pub(crate) fn asked(&self, view: ViewId) -> bool {
        k::rc_lit(&mut self.state.clone(), 2, view.0, false, false, false).unwrap() == 1
    }
}
impl Renderer {
    pub fn unlight(&mut self, view: ViewId) {
        self.lit.unask(view);
    }
    pub fn unlit(&mut self) -> Result<(), Fragment> {
        let fault = k::rc_lit(&mut self.lit.state, 3, 0, false, false, false).unwrap();
        let code = match fault as u32 {
            0 => return Ok(()),
            177 => "E0177",
            179 => "E0179",
            _ => unreachable!(),
        };
        let args = vec![((fault >> 32) as u32).into()];
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        {
            let mut text = vec![0; k::rc_lit_message(fault, &mut []).unwrap() as usize];
            assert_eq!(
                k::rc_lit_message(fault, &mut text).unwrap() as usize,
                text.len()
            );
            Err(Fragment::new(String::from_utf8(text).unwrap(), code, args))
        }
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        {
            Err(Fragment::delivery(code, args))
        }
    }
}
