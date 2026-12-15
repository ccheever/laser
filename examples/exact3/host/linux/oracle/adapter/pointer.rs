use super::{Calls, Host, Http};
use crate::k;
use exact_core_engine::{CoreEngine, DataPath};
use exact_scene::flag;

pub const TOUCH_SLOP: f32 = 8.0;
pub(super) type Contact = [u64; 10];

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
    fn hit(&self, x: f32, y: f32) -> u64 {
        let mut rows = Vec::new();
        if let Some(shown) = &self.presented {
            for c in &shown.controls {
                rows.push(c.node as i32);
                rows.extend(c.rect.values());
                rows.extend(c.clip.values());
            }
        }
        let v = k::lx_hit(x, y, &rows).unwrap();
        assert!(v >> 33 == 0, "rectangle edge overflow");
        v
    }
    fn scroller(&self, x: f32, y: f32, dy: f32, fallback: bool) -> u64 {
        let mut rows = Vec::new();
        if let Some(shown) = &self.presented {
            for c in &shown.scrollers {
                rows.push(c.node as i32);
                rows.extend(c.port.values());
                rows.push(self.room(c.node, dy) as i32);
            }
        }
        let v = k::lx_scroller(x, y, &rows, fallback).unwrap();
        assert!(v >> 33 == 0, "rectangle edge overflow");
        v
    }
    fn pointer(&mut self, event: u32, id: i32, x: f32, y: f32, hit: u64) -> Result<(), String> {
        let mut request = [0; 2];
        let mut op = k::lx_pointer(&mut self.contact, event, id, x, y, hit, &mut request).unwrap();
        if op == 5 {
            let at = |i: usize| f32::from_bits((request[0] >> i) as u32);
            let node = self.scroller(at(0), at(32), f32::from_bits(request[1] as u32), true);
            op = k::lx_pointer(&mut self.contact, 8, id, x, y, node, &mut request).unwrap();
        }
        if op == 0 {
            return Ok(());
        }
        let node = request[0] as u32;
        if op == 2 || op == 4 {
            let flags = self.snapshot.item(node).map_or(0, |it| it.node.flags);
            let focus = k::lx_aim(
                request[0],
                flags & flag::DISABLED != 0,
                flags & (flag::FOCUSABLE | flag::EDITABLE) != 0,
            )
            .unwrap();
            k::lx_focus_by(&mut self.session, focus, 1).unwrap();
        }
        if op == 3 || op == 4 {
            match k::lx_activate(
                self.enabled(node),
                self.editable(node),
                k::lx_pad(&self.session).unwrap(),
                self.pressable(node),
            )
            .unwrap()
            {
                1 => self.ask_keyboard(node),
                2 => return self.press(node),
                _ => {}
            }
        }
        if op == 6 {
            self.scroll_node(node, f32::from_bits(request[1] as u32));
        }
        self.settle()
    }
    pub fn pointer_down(&mut self, x: f32, y: f32) -> Result<(), String> {
        self.pointer(0, 0, x, y, self.hit(x, y))
    }
    pub fn pointer_up(&mut self, x: f32, y: f32) -> Result<(), String> {
        self.pointer(1, 0, x, y, self.hit(x, y))
    }
    pub fn pointer_leave(&mut self) {
        self.pointer(2, 0, 0., 0., 0).unwrap();
    }
    pub fn wheel(&mut self, x: f32, y: f32, dy: f32) -> Result<(), String> {
        let id = self.scroller(x, y, dy, false);
        self.pointer(9, 0, 0., dy, id)
    }
    pub fn touch_down(&mut self, id: i32, x: f32, y: f32) {
        self.pointer(3, id, x, y, self.hit(x, y)).unwrap();
    }
    pub fn touch_move(&mut self, id: i32, x: f32, y: f32) -> Result<(), String> {
        self.pointer(4, id, x, y, 0)
    }
    pub fn touch_up(&mut self, id: i32) -> Result<(), String> {
        self.pointer(5, id, 0., 0., 0)
    }
    pub fn touch_cancel(&mut self) {
        self.pointer(6, 0, 0., 0., 0).unwrap();
    }
    pub fn slop_with(&mut self, v: f32) {
        self.pointer(7, 0, v, 0., 0).unwrap();
    }
}
