// Observe the pinned bare enqueue method. Every observable read is
// recorded in order, even when the resulting sample is absent.
use std::cell::Cell;
use std::collections::VecDeque;
const QUEUE_BOUND: usize = 16;

#[derive(Clone, Copy, PartialEq)]
enum Event { Clock {}, Other }
enum Verdict { Queued, QueueFull }

struct QueuedInput {
    arrival_ms: Option<f64>,
    event: Event,
    #[cfg(exact_native)]
    secure: bool,
}
struct Timing<'a> {
    clock: Option<Box<dyn FnMut() -> f64 + 'a>>,
}
#[derive(Clone, Copy)]
struct Data<'a> {
    scheduled: bool,
    order: &'a Cell<u32>,
}
impl Data<'_> {
    fn has_schedule(self) -> bool {
        self.order.set(self.order.get()*8+2);
        self.scheduled
    }
}
struct Links<'a> { data: Option<Data<'a>> }
struct Engine<'a, const DATA: bool> {
    order: &'a Cell<u32>,
    secret: bool,
    queue: VecDeque<QueuedInput>,
    timing: Timing<'a>,
    links: Links<'a>,
}

impl<const DATA: bool> Engine<'_, DATA> {
    fn secure(&self, _: &Event) -> bool {
        self.order.set(self.order.get()*8+1);
        self.secret
    }
    // PINNED_METHOD
}

fn trial<const DATA: bool>(bits: u32, n: usize) {
    let order = Cell::new(0);
    let sample = || {
        order.set(order.get()*8+3);
        f64::from_bits(0xfff8000012345678)
    };
    let mut engine = Engine::<DATA> {
        order: &order,
        secret: bits & 2 != 0,
        queue: (0..n).map(|_| QueuedInput {
            arrival_ms: None,
            event: Event::Other,
            #[cfg(exact_native)]
            secure: false,
        }).collect(),
        timing: Timing { clock: (bits & 4 != 0).then(|| Box::new(sample) as _) },
        links: Links { data: (bits & 8 != 0).then_some(Data { scheduled: bits & 16 != 0, order: &order }) },
    };
    let event = if bits & 32 != 0 { Event::Clock {} } else { Event::Other };
    let verdict = engine.enqueue(event, bits & 1 != 0, bits & 64 != 0);
    let mut tag = 0;
    match verdict {
        Verdict::Queued => {
            assert_eq!(engine.queue.len(), n+1);
            let item = engine.queue.back().unwrap();
            assert!(item.event == event);
            tag = 1;
            #[cfg(exact_native)]
            if item.secure { tag |= 2; }
            if let Some(ms) = item.arrival_ms {
                assert_eq!(ms.to_bits(), 0xfff8000012345678);
                tag |= 4;
            }
        }
        Verdict::QueueFull => assert_eq!(engine.queue.len(), n),
    }
    let native = u8::from(cfg!(exact_native));
    println!("[{native},{},{bits},{n},{tag},{}]", u8::from(DATA), order.get());
}

fn main() {
    for bits in 0..128 {
        for n in [0,15,16] {
            trial::<false>(bits, n);
            trial::<true>(bits, n);
        }
    }
}
