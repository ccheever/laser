// The pinned method is inserted unchanged into this measured environment.
// Stub only the displayed-target lookup, layout setter and dirty flag.
use std::cell::Cell;
mod exact_scene {
    pub enum Kind { NativeView = 27 }
    pub struct Target {
        pub revision: u64,
        pub node: u32,
        pub generation: u64,
    }
}
enum Verdict { Dropped, AppRefused, Ended, Accepted }
struct Status { flight: bool, changed: bool }
impl Status {
    fn in_flight(&self) -> bool { self.flight }
    fn changed(&mut self, value: bool) {
        assert!(!value && !self.changed);
        self.changed = true;
    }
}
struct Header { revision: u64 }
struct Node { kind: u32, generation: u64 }
struct Item { node: Node }
struct Scene { header: Header, item: Option<Item>, reads: Cell<u8> }
impl Scene {
    fn item(&self, n: u32) -> Option<&Item> {
        assert_eq!(n, 7);
        self.reads.set(self.reads.get() + 1);
        self.item.as_ref()
    }
}
struct View { status: Status }
struct Receiver { refused: Vec<u64> }
struct Session { fail: bool, calls: u8 }
impl Session {
    fn set_intrinsic_size(&mut self, id: u32, size: Option<(f32, f32)>) -> Result<(), ()> {
        assert_eq!(id, 19);
        assert!(size.is_some());
        self.calls += 1;
        if self.fail { Err(()) } else { Ok(()) }
    }
}
struct Host {
    session: Option<Session>,
    view: View,
    receiver: Receiver,
    scene: Scene,
    lookups: Cell<u8>,
}
impl Host {
    fn displayed(&self, target: exact_scene::Target,
        accepts: impl Fn(&Scene, &exact_scene::Target) -> bool) -> Option<u32> {
        self.lookups.set(self.lookups.get() + 1);
        accepts(&self.scene, &target).then_some(19)
    }
    // PINNED_METHOD
}

fn main() {
    let edge = [0u32, 0x80000000, 1, 0x007fffff, 0x00800000, 0x3f800000,
                0x7f7fffff, 0x7f800000, 0x7f800001, 0xff800000, 0xbf800000];
    for mask in 0u32..256 {
        let rev = if mask & 2 != 0 { 0 } else { 0x1_0000_0004 };
        let gen = 0x1_0000_0007;
        let mut h = Host {
            view: View { status: Status { flight: mask & 1 != 0, changed: false } },
            scene: Scene {
                header: Header { revision: rev + u64::from(mask & 4 != 0) },
                item: (mask & 8 == 0).then_some(Item { node: Node {
                    kind: if mask & 16 == 0 { 27 } else { 28 },
                    generation: gen + u64::from(mask & 32 != 0),
                }}),
                reads: Cell::new(0),
            },
            receiver: Receiver { refused: vec![1, 4, u64::MAX] },
            session: (mask & 64 == 0).then_some(Session { calls: 0, fail: mask & 128 != 0 }),
            lookups: Cell::new(0),
        };
        let mut run = |width: u32, height: u32, reject: bool| {
            h.view.status.changed = false;
            if let Some(session) = &mut h.session { session.calls = 0; }
            h.lookups.set(0);
            h.scene.reads.set(0);
            if reject { h.receiver.refused.insert(2, rev); }
            let target = exact_scene::Target { revision: rev, generation: gen, node: 7 };
            let v = h.set_native_intrinsic(target, (f32::from_bits(width), f32::from_bits(height)));
            if reject { h.receiver.refused.remove(2); }
            let calls = h.session.as_ref().map_or(0, |s| s.calls);
            let trace = v as u8 | h.lookups.get()<<2 | h.scene.reads.get()<<3 |
                calls<<4 | (h.view.status.changed as u8)<<5;
            println!("[{mask},{width},{height},{reject},{trace}]");
        };
        run(0x3f800000, 0x3f800000, false);
        if mask == 0 {
            run(0, 0, true);
            for w in edge {
                for h in edge { run(w, h, false); }
            }
        }
        run(0, 0, false);
    }
}
