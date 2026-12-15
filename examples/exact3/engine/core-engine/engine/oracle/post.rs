// The fixture records the observable calls of the pinned post method.
#![allow(dead_code)]
enum Event {
    Shown { input: Box<Event> },
    Native {},
    Submit {},
    Other,
}
#[repr(u32)]
enum Verdict {
    Accepted = 1,
    Blocked,
    Refused,
    WrongSession,
    AppRefused,
}
struct Sites {
    submit: bool,
}
struct View {
    sites: Sites,
}
struct Receiver {
    captured: bool,
}
struct Probe {
    receiver: Receiver,
    view: View,
    bits: u32,
    order: u32,
}

impl Probe {
    fn sync_auth_fence(&mut self) -> bool {
        self.order = 8 * self.order + 1;
        self.receiver.captured = self.bits & 1 != 0;
        self.receiver.captured
    }
    fn refuses_raw_clock(&mut self, _: &Event) -> bool {
        self.order = 8 * self.order + 2;
        self.bits & 4 != 0
    }
    fn refused_at_posting(&mut self, _: &Event) -> Option<Verdict> {
        self.order = 8 * self.order + 3;
        (self.bits & 8 != 0).then_some(Verdict::Refused)
    }
    fn enqueue(&mut self, _: Event, secure: bool, captured: bool) -> Verdict {
        assert!(!secure && !captured);
        self.order = 8 * self.order + 4;
        if self.bits & 16 != 0 {
            Verdict::Blocked
        } else {
            Verdict::Accepted
        }
    }

    // PINNED_METHOD
}

fn main() {
    for bits in 0..32 {
        for kind in 0..5 {
            let event = match kind {
                0 => Event::Other,
                1 => Event::Shown { input: Box::new(Event::Other) },
                2 => Event::Shown { input: Box::new(Event::Submit {}) },
                3 => Event::Submit {},
                _ => Event::Native {},
            };
            let mut probe = Probe {
                receiver: Receiver { captured: bits & 1 == 0 },
                view: View { sites: Sites { submit: bits & 2 != 0 } },
                bits,
                order: 0,
            };
            let native = u32::from(cfg!(exact_native));
            let clock = u32::from(!cfg!(exact_core_no_std));
            let verdict = probe.post(event) as u32;
            println!("[{native},{clock},{kind},{bits},{verdict},{}]", probe.order);
        }
    }
}
