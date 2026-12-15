#![allow(dead_code, unused_imports)]
use exact_game_core::*;
#[path = "cues.rs"]
mod cues;

fn main() {
    traces();
    println!("pub fn test_gc_delivery_names() -> bool:");
    for (i, kind) in [cues::RANG, cues::ECHOED, CueKind::named(""), CueKind::named("鐘\0🎵")]
        .into_iter().enumerate()
    {
        let bytes: String = kind.name.bytes().map(|b| format!("\\x{b:02x}")).collect();
        println!("\tlet k{i}=gc_cue_kind_named(b\"{bytes}\")");
        println!("\tif k{i}.valid!=1 or k{i}.id!={}: return false", kind.id);
    }
    println!("\tlet bad=gc_cue_kind_named(b\"abc\\xff\")");
    println!("\treturn bad.valid==0 and bad.id==0");
}

mod sim {
    pub use exact_game_core::Lifetime;
}
#[path = "outbox.rs"]
mod reference;

#[derive(Default)]
struct Trace {
    state: reference::Outbox,
    wire: Vec<u8>,
}
impl Trace {
    fn item(&mut self, data: &[u8]) {
        self.wire.extend((data.len() as u32).to_le_bytes());
        self.wire.extend(data);
    }
    fn finish(&mut self, steps: u64) {
        self.wire.extend(steps.to_le_bytes());
        self.wire.extend(self.state.digest.to_le_bytes());
        self.wire.extend((self.state.messages.len() as u32).to_le_bytes());
        self.wire.extend((self.state.cues.len() as u32).to_le_bytes());
    }
    fn cue(&mut self, tick: u64, kind: u64, source: Option<Entity>, bytes: &[u8], mode: u8) {
        let mut steps = 0;
        self.state.cue((Tick(tick), kind, source), bytes.to_vec(), ((mode == 2, mode == 3), &mut steps));
        self.wire.push(mode);
        self.item(&data::encode(self.state.cues.last().unwrap()));
        self.finish(steps);
    }
    fn msg(&mut self, tick: u64, topic: &str, bytes: &[u8]) {
        self.state.message(reference::Message { tick: Tick(tick), topic: topic.into(), payload: bytes.to_vec() });
        self.wire.push(0);
        self.item(&data::encode(self.state.messages.last().unwrap()));
        self.finish(0);
    }
    fn drain(&mut self, through: u64, discard: bool) {
        self.wire.push(if discard { 5 } else { 4 });
        self.wire.extend(through.to_le_bytes());
        if discard {
            self.state.discard(through);
        } else {
            let (m, c) = self.state.take(through);
            self.item(&data::encode(&m));
            self.item(&data::encode(&c));
        }
        self.finish(0);
    }
    fn snapshot(&mut self) {
        self.state = self.state.clone();
        self.wire.push(6);
        self.finish(0);
    }
    fn save(&self, name: &str) {
        let bytes: String = self.wire.iter().map(|b| format!("\\x{b:02x}")).collect();
        println!("pub fn test_gc_delivery_{name}() -> bool:");
        println!("\treturn gc_delivery_replay(b\"{bytes}\")");
        std::fs::write(format!("{name}.bin"), &self.wire).unwrap();
    }
}

fn traces() {
    let a = cues::RANG.id;
    let b = cues::ECHOED.id;
    let max = Some(Entity { index: u32::MAX, generation: u32::MAX });
    for mode in 1..=3 {
        let mut t = Trace::default();
        t.drain(0, false);
        t.msg(0, "", &[]);
        t.cue(1, a, None, &[], mode);
        t.cue(1, a, max, &[255], mode);
        t.drain(1, false);
        t.msg(1, "鐘\0🎵", &[0,255,1]);
        t.cue(1, a, None, &[5], mode);
        t.cue(1, b, max, &[5], mode);
        t.snapshot();
        t.cue(1, a, max, &[4], mode);
        t.msg(2, "kept", &[6]);
        t.cue(2, a, max, &[2], mode);
        t.drain(2, false);
        t.cue(2, a, max, &[1], mode);
        t.drain(2, true);
        t.msg(u64::MAX, "last", &[9]);
        t.cue(u64::MAX, u64::MAX, None, &[0], mode);
        t.drain(u64::MAX, true);
        t.cue(u64::MAX, u64::MAX, None, &[0], mode);
        t.drain(u64::MAX, false);
        t.save(&format!("mixed_{mode}"));
    }
    let mut x = 0x973b6c8a134f7171u64;
    for batch in 0..6 {
        let mut t = Trace::default();
        for i in 0..39 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let source = Some(Entity { index: (x%5) as u32, generation: (x%3) as u32 });
            let body = x.to_le_bytes();
            t.cue(0, if x&1==0 {a} else {b}, source, &body[..(x%9) as usize], 1);
            if i%7==0 { t.msg(0, "x", &body); }
        }
        t.snapshot();
        t.cue(0, a, None, &[99], 1);
        t.drain(1, false);
        t.save(&format!("seed_{batch}"));
    }
}
