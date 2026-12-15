use super::{After, Calls, Host, Http};
use crate::{k, keymap, Held, Keys};
use exact_core_engine::{CoreEngine, DataPath};
impl<
        C: Calls,
        H: Http,
        const DATA: bool,
        const EDITS: bool,
        const ROUTES: bool,
        const SELECT: u32,
    > Host<C, H, DATA, EDITS, ROUTES, SELECT>
where
    CoreEngine<DATA, EDITS, ROUTES, SELECT>: DataPath,
{
    pub fn keys_are(&mut self, keys: Keys) {
        self.keys = keys;
        k::lx_device(&mut self.session, matches!(keys, Keys::Keypad(_))).unwrap();
    }
    pub fn keys_held(&mut self, codes: &[u32]) {
        k::lx_reset_keys(&mut self.session, codes).unwrap();
    }
    pub fn key_down(&mut self, code: u32, repeat: bool) -> Result<After, String> {
        if k::lx_pad(&self.session).unwrap() {
            let Keys::Keypad(pad) = self.keys else {
                unreachable!()
            };
            let codes: Vec<_> = pad.iter().map(|p| p.0).collect();
            return match pad.get(k::lx_keypad(&codes, code).unwrap() as usize) {
                Some(&(_, key)) => self.strike(key, repeat),
                None => Ok(After::Stay),
            };
        }
        let r = k::lx_key_event(&mut self.session, code, true, repeat).unwrap();
        if r & 256 == 0 {
            return Ok(After::Stay);
        }
        let held = Held::of(r as u8);
        self.stroke(keymap::key(code, held.shift).unwrap().1, held, repeat)
    }
    pub fn key_up(&mut self, code: u32) {
        k::lx_key_event(&mut self.session, code, false, false).unwrap();
    }
    pub fn stroke(&mut self, name: &str, held: Held, repeat: bool) -> Result<After, String> {
        let field = |s: &Self| s.live_focus().filter(|&f| s.editable(f));
        if k::lx_shortcut(name.as_bytes(), held.mask(), field(self).is_some()).unwrap() {
            let hit = self.answers(name, held);
            match k::lx_button_action(
                hit.is_some(),
                hit.is_some_and(|id| self.enabled(id)),
                repeat,
            )
            .unwrap()
            {
                1 => return Ok(self.after()),
                2 => {
                    self.press(hit.unwrap())?;
                    return Ok(self.after());
                }
                _ => {}
            }
        }
        let heard = self.heard(name)?;
        let focus = self.live_focus();
        let op = k::lx_stroke(
            name.as_bytes(),
            held.mask(),
            repeat,
            heard,
            !self.companion.open_modals.is_empty(),
            field(self).is_some(),
            focus.is_some(),
        )
        .unwrap();
        if op == 0 {
            return Ok(self.after());
        }
        k::lx_show_focus(&mut self.session).unwrap();
        match op {
            1 => {}
            2 => {
                let stops: Vec<_> = self.stops(true).into_iter().map(|p| p.0).collect();
                let next = k::lx_tab(
                    &self.snapshot.all_reading_order(),
                    &stops,
                    k::lx_focus(&self.session).unwrap(),
                    held.shift,
                )
                .unwrap();
                if next != 0 {
                    self.focus_by_key(next as u32);
                }
            }
            3 => {
                self.back()?;
            }
            4 => {
                let node = focus.unwrap();
                let text = self.field_text(node).as_bytes();
                let mut bytes = vec![
                    0;
                    u32::try_from(k::lx_edit_room(text.len().try_into().unwrap()).unwrap())
                        .expect("edit buffer exceeds portable size")
                        as usize
                ];
                let n = k::lx_edit(text, name.as_bytes(), &mut bytes).unwrap();
                if n != u32::MAX {
                    bytes.truncate(n as usize);
                    self.type_text(node, String::from_utf8(bytes).unwrap());
                }
            }
            5 => self.press(focus.unwrap())?,
            6..=11 => self.scroll_by(|p| k::lx_page(op, p).unwrap()),
            _ => unreachable!(),
        }
        self.settle()?;
        Ok(self.after())
    }
}
