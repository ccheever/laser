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
        self.stale = true;
    }
    pub fn keys_held(&mut self, codes: &[u32]) {
        self.modifiers = k::lx_held_codes(codes).unwrap() as u8;
    }
    pub fn key_down(&mut self, code: u32, repeat: bool) -> Result<After, String> {
        if let Keys::Keypad(pad) = self.keys {
            let codes: Vec<_> = pad.iter().map(|p| p.0).collect();
            return match pad.get(k::lx_keypad(&codes, code).unwrap() as usize) {
                Some(&(_, key)) => self.strike(key, repeat),
                None => Ok(After::Stay),
            };
        }
        let r = k::lx_physical(self.modifiers.into(), code, true, repeat).unwrap();
        self.modifiers = r as u8;
        if r & 256 == 0 {
            return Ok(After::Stay);
        }
        let held = Held::of(self.modifiers);
        self.stroke(keymap::key(code, held.shift).unwrap().1, held, repeat)
    }
    pub fn key_up(&mut self, code: u32) {
        self.modifiers = k::lx_physical(self.modifiers.into(), code, false, false).unwrap() as u8;
    }
    pub fn stroke(&mut self, name: &str, held: Held, repeat: bool) -> Result<After, String> {
        let field = |s: &Self| s.live_focus().filter(|&f| s.editable(f));
        if k::lx_shortcut(name.as_bytes(), held.mask(), field(self).is_some()).unwrap() {
            if let Some(id) = self.answers(name, held) {
                if !repeat && self.enabled(id) {
                    self.press(id)?;
                }
                return Ok(self.after());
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
        self.stale |= !self.ring;
        self.ring = true;
        match op {
            1 => {}
            2 => {
                let stops: Vec<_> = self.stops(true).into_iter().map(|p| p.0).collect();
                let next = k::lx_tab(
                    &self.snapshot.all_reading_order(),
                    &stops,
                    self.focus.map_or(0, |n| 4294967296 + n as u64),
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
                let mut bytes = vec![0; text.len() + 4];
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
