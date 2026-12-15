#![allow(dead_code)]
type Capability = u64;
type Arrival = u64;
type Reply = String;
type Viewport = u64;
type ArmedDeadline = u64;
#[derive(Clone, Copy, PartialEq)]
enum Verdict { Accepted, Idle, Suspended, QueueFull, AppRefused }

struct Probe {
    calls: u32,
    result: Verdict,
    at: Option<Arrival>,
}
impl Probe {
    fn see(&mut self, op: u32) {
        self.calls = self.calls * 16 + op;
    }
    fn sync_auth_fence(&mut self) -> bool {
        self.see(1);
        self.at.is_some()
    }
    fn deliver_reply(&mut self, c: &Capability, r: Reply) -> Verdict {
        assert_eq!((*c, r.as_str()), (u64::MAX, "reply"));
        self.see(2);
        self.result
    }
    fn replay_delivered(&mut self, c: &Capability, r: Reply, at: Option<Arrival>) -> Verdict {
        assert_eq!((*c, r.as_str(), at), (u64::MAX, "reply", self.at));
        self.see(3);
        self.result
    }
    fn resize_viewport<const POSTED: bool>(&mut self, v: Viewport, at: Option<Arrival>) -> Verdict {
        assert_eq!((POSTED, v, at), (false, u64::MAX, None));
        self.see(4);
        self.result
    }
    fn resize_recorded_viewport(&mut self, v: Viewport, at: Option<Arrival>) -> (Verdict, Option<Arrival>) {
        assert_eq!((v, at), (u64::MAX, self.at));
        self.see(7);
        (self.result, at)
    }
    fn capture_arm(&mut self) -> Option<ArmedDeadline> {
        self.see(8);
        self.at
    }
    fn queue_deadline(&mut self, arm: ArmedDeadline, ms: f64) -> Verdict {
        assert_eq!((arm, ms.to_bits()), (u64::MAX, 1 << 63));
        self.see(10);
        self.result
    }

    // PINNED_METHODS
}

fn main() {
    use Verdict::*;
    for result in [Accepted, Idle, Suspended, QueueFull, AppRefused] {
        for at in [None, Some(u64::MAX)] {
            for op in 0..6 {
                let mut probe = Probe { calls: 0, result, at };
                let out = match op {
                    0 => probe.deliver(&u64::MAX, "reply".into()) as u32,
                    #[cfg(not(exact_core_no_std))]
                    1 => probe.replay_delivery(&u64::MAX, "reply".into(), at) as u32,
                    2 => probe.resize(u64::MAX) as u32,
                    #[cfg(not(exact_core_no_std))]
                    3 => {
                        let (v, actual) = probe.resize_recorded(u64::MAX, at);
                        assert_eq!(at, actual);
                        v as u32
                    }
                    4 => match probe.armed_deadline() {
                        None => 5,
                        Some(id) => { assert_eq!(id, u64::MAX); 6 }
                    },
                    5 => probe.post_deadline(u64::MAX, -0.0) as u32,
                    _ => continue,
                };
                println!("[{},{op},{},{},{out},{}]", u32::from(!cfg!(exact_core_no_std)),
                         result as u32, u32::from(at.is_some()), probe.calls);
            }
        }
    }
}
